use crate::models::form::FormStatus;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BotError {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("discord error")]
    Discord(#[from] serenity::Error),
    #[error("s3 upload error: {0}")]
    S3Upload(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("validation error: {0:?}")]
    Validation(Vec<String>),
    #[error("unauthorized")]
    Unauthorized,
    #[error("form not found")]
    FormNotFound,
    #[error("form already processed: {0:?}")]
    FormAlreadyProcessed(FormStatus),
    #[error("invalid table: {0}")]
    InvalidTable(String),
    #[error("invalid field: {0}")]
    InvalidField(String),
    #[error("parse error: {0}")]
    ParseError(String),
    #[error("rate limited: {0}")]
    RateLimited(String),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl BotError {
    pub fn user_message(&self) -> &str {
        match self {
            Self::Database(_) | Self::Internal(_) => "Something went wrong while saving that form.",
            Self::Discord(_) => "Discord rejected that action.",
            Self::S3Upload(_) => "The attachment upload failed.",
            Self::Config(_) => "The bot configuration is invalid.",
            Self::Validation(_) => "Some fields need to be corrected.",
            Self::Unauthorized => "You are not allowed to do that.",
            Self::FormNotFound => "That form could not be found.",
            Self::FormAlreadyProcessed(_) => "That form was already processed.",
            Self::InvalidTable(_) => "That form type is not supported.",
            Self::InvalidField(_) => "That field cannot be edited.",
            Self::ParseError(_) => "I could not understand that value.",
            Self::RateLimited(_) => "You're doing that too quickly. Please try again shortly.",
        }
    }
}
