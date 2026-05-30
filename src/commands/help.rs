use crate::{
    services::role_service,
    validation::choices::HelpTopic,
    BotError,
};
use poise::serenity_prelude::CreateEmbed;

#[derive(Clone, Copy)]
struct HelpSection {
    title: &'static str,
    min_level: u8,
    summary: &'static str,
    commands: &'static [&'static str],
    notes: &'static [&'static str],
}

const SECTIONS: &[HelpSection] = &[
    HelpSection {
        title: "General",
        min_level: 1,
        summary: "Day-to-day commands available to every staff member.",
        commands: &[
            "/recruitment",
            "/lookup player",
            "/lookup recruitment",
            "/lookup invoice",
            "/lookup mall-shop",
            "/stats",
            "/leaderboard",
            "/payment-report",
            "/help",
        ],
        notes: &[
            "Use screenshot attachments whenever a form asks for proof or verification.",
            "Submission commands validate required values before writing to the database.",
        ],
    },
    HelpSection {
        title: "Forms & Submissions",
        min_level: 1,
        summary: "Primary workflow for submitting structured staff forms.",
        commands: &[
            "/recruitment",
            "/progress",
            "/invoice",
            "/mall-shop",
            "/supplier",
            "/demolition-report",
            "/demolition-request",
            "/eviction-report",
            "/scroll-completion",
        ],
        notes: &[
            "Approval and log embeds keep the full submitted payload and every screenshot.",
            "Choice-based fields are locked to valid values so invalid strings are rejected in the UI.",
        ],
    },
    HelpSection {
        title: "Approvals & Review",
        min_level: 2,
        summary: "Queue management and moderation tools for reviewers.",
        commands: &[
            "/approval list-pending",
            "/approval list-held",
            "/approval resend-pending",
            "/approval approve-all",
            "/approval bulk-deny",
        ],
        notes: &[
            "Use resend when a submission needs a fresh approval post with the latest data.",
            "Held and denied forms preserve audit history, notes, and attachment references.",
        ],
    },
    HelpSection {
        title: "Operations & Analytics",
        min_level: 4,
        summary: "Reporting, export, and oversight tools for senior staff.",
        commands: &[
            "/form-history",
            "/analytics",
            "/audit-log",
            "/export-csv",
            "/form-edit",
            "/stats",
        ],
        notes: &[
            "These commands are read-heavy and are intended for investigation or reporting workflows.",
            "Edits stay rate-limited to protect the approval pipeline.",
        ],
    },
    HelpSection {
        title: "Administration",
        min_level: 5,
        summary: "Guild configuration and bot maintenance controls.",
        commands: &[
            "/admin set-approval-channel",
            "/admin set-log-channel",
            "/admin set-community-guild",
            "/admin set-player-role",
            "/admin set-mall-shop-alert-channel",
            "/admin role",
            "/admin view-config",
            "/admin status",
            "/admin recalculate-reputation",
            "/admin refresh-stats",
            "/admin set-bonus",
            "/admin shutdown",
        ],
        notes: &[
            "Configuration commands update guild routing, alerting, and role automation.",
            "Status and config views are intentionally ephemeral so the output stays private.",
        ],
    },
];

fn section_for_topic(topic: HelpTopic) -> &'static HelpSection {
    match topic {
        HelpTopic::Overview => &SECTIONS[0],
        HelpTopic::Forms => &SECTIONS[1],
        HelpTopic::Approvals => &SECTIONS[2],
        HelpTopic::Admin => &SECTIONS[4],
    }
}

fn topic_description(topic: HelpTopic) -> &'static str {
    match topic {
        HelpTopic::Overview => "A concise map of the bot's most common workflows.",
        HelpTopic::Forms => "Submission commands, file requirements, and validation hints.",
        HelpTopic::Approvals => "Review queues and moderation flows.",
        HelpTopic::Admin => "Owner and admin controls for configuration, health, and maintenance.",
    }
}

fn visible_sections(level: u8) -> impl Iterator<Item = &'static HelpSection> {
    SECTIONS.iter().filter(move |section| level >= section.min_level)
}

fn format_commands(commands: &[&str]) -> String {
    commands.join("\n")
}

/// Show a role-aware command guide with concise usage notes.
#[poise::command(slash_command)]
pub async fn help(
    ctx: crate::Context<'_>,
    topic: Option<HelpTopic>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let level = role_service::permission_level(&ctx.data().pool, ctx.author().id.get())
        .await
        .unwrap_or(1);

    let mut embed = CreateEmbed::new()
        .title("ReCrep Command Guide")
        .description("A role-aware overview of the workflows available to this account.")
        .color(crate::embeds::palette::BLURPLE)
        .footer(serenity::builder::CreateEmbedFooter::new(
            "💡 Screenshots are grouped automatically in approval and log embeds.",
        ))
        .field("Your access tier", format!("Level {level}"), true);

    match topic {
        Some(topic) => {
            let section = section_for_topic(topic);
            embed = embed
                .field("Topic", topic.as_str(), true)
                .field("Summary", topic_description(topic), false)
                .field("Access requirement", format!("Level {}", section.min_level), true);

            if level < section.min_level {
                embed = embed.field(
                    "Status",
                    "Locked for your current access level. Ask a higher-tier staff member to review or grant access.",
                    false,
                );
            } else {
                embed = embed.field("Available commands", format_commands(section.commands), false);
            }

            for note in section.notes {
                embed = embed.field("Notes", *note, false);
            }
        }
        None => {
            for section in visible_sections(level) {
                let body = format!(
                    "{}\nAccess: Level {}\n\n{}",
                    section.summary,
                    section.min_level,
                    format_commands(section.commands),
                );
                embed = embed.field(section.title, body, false);
            }
        }
    }

    ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true)).await?;
    Ok(())
}
