use crate::{config::Config, BotError};
use aws_sdk_s3::{primitives::ByteStream, Client};
use bytes::Bytes;
use serenity::model::channel::Attachment;
use std::{path::Path, time::Duration};
use uuid::Uuid;

const PRESIGN_TTL_SECS: u64 = 60 * 60 * 24 * 7;

fn extension_from_filename(filename: &str) -> Option<String> {
    Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
}

fn object_key_from_url(config: &Config, url: &str) -> Option<String> {
    // Strip query string (presigned params) first.
    let url = url.split('?').next().unwrap_or(url).trim_end_matches('/');

    // Match against the public base URL.
    let prefix = config.s3_public_base_url.trim_end_matches('/');
    if let Some(rest) = url.strip_prefix(prefix) {
        return Some(rest.trim_start_matches('/').to_string());
    }

    // Fall back to bucket-path style (endpoint/bucket/key) for any URLs stored
    // before S3_PUBLIC_BASE_URL was mandatory.
    let marker = format!("/{}/", config.s3_bucket_name);
    url.find(&marker).map(|idx| url[idx + marker.len()..].to_string())
}

async fn presigned_get_url(client: &Client, config: &Config, key: &str) -> Result<String, BotError> {
    use aws_sdk_s3::presigning::PresigningConfig;
    let cfg = PresigningConfig::expires_in(Duration::from_secs(PRESIGN_TTL_SECS))
        .map_err(|e| BotError::S3Upload(e.to_string()))?;
    let req = client
        .get_object()
        .bucket(&config.s3_bucket_name)
        .key(key)
        .presigned(cfg)
        .await
        .map_err(|e| BotError::S3Upload(e.to_string()))?;
    Ok(req.uri().to_string())
}

pub async fn upload_attachment(
    client: &Client,
    config: &Config,
    data: Bytes,
    filename: &str,
    content_type: &str,
) -> Result<String, BotError> {
    let filename = Path::new(filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("upload")
        .to_string();
    if !content_type.starts_with("image/") {
        return Err(BotError::S3Upload(format!("{filename} is not an image")));
    }
    let ext = extension_from_filename(&filename)
        .ok_or_else(|| BotError::S3Upload("missing file extension".into()))?;
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
        return Err(BotError::S3Upload(format!("unsupported image extension: {ext}")));
    }

    let key = format!("{}.{}", Uuid::new_v4(), ext);
    client
        .put_object()
        .bucket(&config.s3_bucket_name)
        .key(&key)
        .body(ByteStream::from(data))
        .content_type(content_type)
        .send()
        .await
        .map_err(|e| BotError::S3Upload(e.to_string()))?;

    // Always return the public URL — S3_PUBLIC_BASE_URL is required and validated
    // at startup to be publicly reachable, so this URL is safe to embed in Discord.
    Ok(config.public_url_for_key(&key))
}

pub async fn delete_by_url(client: &Client, config: &Config, url: &str) -> Result<(), BotError> {
    let key = object_key_from_url(config, url)
        .ok_or_else(|| BotError::S3Upload("could not parse object key from url".into()))?;
    client
        .delete_object()
        .bucket(&config.s3_bucket_name)
        .key(key)
        .send()
        .await
        .map_err(|e| BotError::S3Upload(e.to_string()))?;
    Ok(())
}

pub async fn upload_multiple(
    client: &Client,
    config: &Config,
    attachments: &[Attachment],
) -> Result<Vec<String>, BotError> {
    use futures::future::join_all;
    let uploads = attachments.iter().cloned().map(|att| {
        let client = client.clone();
        let config = config.clone();
        async move {
            let ct = att
                .content_type
                .clone()
                .unwrap_or_else(|| "application/octet-stream".into());
            let data = att.download().await.map_err(|e| BotError::S3Upload(e.to_string()))?;
            upload_attachment(&client, &config, Bytes::from(data), &att.filename, &ct).await
        }
    });

    let results = join_all(uploads).await;
    let mut out = Vec::with_capacity(results.len());
    for res in results {
        out.push(res?);
    }
    Ok(out)
}

pub async fn upload_html_report(
    client: &Client,
    config: &Config,
    key: &str,
    html: &str,
) -> Result<String, BotError> {
    client
        .put_object()
        .bucket(&config.s3_bucket_name)
        .key(key)
        .body(ByteStream::from(html.as_bytes().to_vec()))
        .content_type("text/html; charset=utf-8")
        .send()
        .await
        .map_err(|e| BotError::S3Upload(e.to_string()))?;

    // HTML reports (payment reports, CSV exports) are linked in Discord messages.
    // Use the public base URL so the link works. S3_PUBLIC_BASE_URL is required
    // and validated at startup, so this will never be a localhost address.
    Ok(config.public_url_for_key(key))
}

/// Generate a short-lived presigned URL for private access to an S3 object.
/// Only used for internal tooling — never embed these in Discord messages.
pub async fn presigned_url_for_key(
    client: &Client,
    config: &Config,
    key: &str,
) -> Result<String, BotError> {
    presigned_get_url(client, config, key).await
}
