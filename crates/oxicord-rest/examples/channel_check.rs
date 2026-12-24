//! Tries the write-related REST endpoints for a text channel with a real token.
//!
//!     DISCORD_TOKEN=... CHANNEL_ID=... cargo run -p oxicord-rest --example channel_check
//!
//! Environment variables:
//! - `DISCORD_TOKEN` (required): the bot token.
//! - `CHANNEL_ID` (required): the ID of the text channel to try.
//! - `STEP_DELAY` (optional, default 0): seconds to pause after each step (fractions allowed; for following along in the Discord UI).
//! - `RUST_LOG` (optional, default `info`): the log verbosity.
//!
//! Tries, in order, sending, the typing indicator, fetching, editing, replying, sending with a file,
//! reactions, pinning, threads, bulk delete, and delete, printing the result of each step.
//! The messages, threads, and pin notices it created are deleted at the end (nothing is left in the channel).

use std::fmt::Debug;
use std::time::Duration;

use oxicord_model::{
    self as model, BulkDeleteMessageIds, ChannelId, CreateThread, EditMessage, MessageId,
    MessageReference, MessageType, Nullable,
};
use oxicord_rest::endpoints::{
    AddMyMessageReaction, BulkDeleteMessages, CreateMessage, CreatePin, CreateThreadFromMessage,
    DeleteChannel, DeleteMessage, DeleteMyMessageReaction, DeletePin, GetMessage,
    ListMessageReactionsByEmoji, ListMessages, ListPins, TriggerTypingIndicator, UpdateMessage,
};
use oxicord_rest::{File, Request, Rest};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// A required environment variable. If unset, stops and names it.
fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

/// `STEP_DELAY` (0 if unset). If it is not a number, stops and names the variable.
fn step_delay() -> Result<Duration> {
    match std::env::var("STEP_DELAY") {
        Err(_) => Ok(Duration::ZERO),
        Ok(s) => s
            .parse::<f64>()
            .ok()
            .and_then(|secs| Duration::try_from_secs_f64(secs).ok())
            .ok_or_else(|| format!("invalid STEP_DELAY: {s}").into()),
    }
}

/// Sends one step and prints the result. Moves on to the next step even if it fails.
async fn step<R>(rest: &Rest, delay: Duration, label: &str, request: &R) -> Option<R::Response>
where
    R: Request + Sync,
    R::Response: Debug,
{
    tokio::time::sleep(delay).await;
    match rest.send(request).await {
        Ok(response) => {
            println!("OK  {label}");
            Some(response)
        }
        Err(e) => {
            println!("NG  {label}: {e} ({:?})", std::error::Error::source(&e));
            None
        }
    }
}

fn text(content: &str) -> model::CreateMessage {
    model::CreateMessage {
        content: Some(content.into()),
        ..model::CreateMessage::default()
    }
}

/// Reads `RUST_LOG`, or `default` if unset. If the value is invalid, stops and names the variable.
fn log_filter(default: &str) -> Result<tracing_subscriber::EnvFilter> {
    match std::env::var("RUST_LOG").as_deref() {
        Err(_) | Ok("") => Ok(default.into()),
        Ok(value) => tracing_subscriber::EnvFilter::try_new(value)
            .map_err(|e| format!("invalid RUST_LOG: {e}").into()),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(log_filter("info")?)
        .init();

    let token = env("DISCORD_TOKEN")?;
    let channel: ChannelId = env("CHANNEL_ID")?
        .parse()
        .map_err(|_| "invalid CHANNEL_ID: not an ID")?;
    let delay = step_delay()?;
    let rest = Rest::new(&token)?;
    let mut made: Vec<MessageId> = Vec::new();

    step(
        &rest,
        delay,
        "typing indicator",
        &TriggerTypingIndicator::new(channel),
    )
    .await;

    let Some(first) = step(
        &rest,
        delay,
        "send",
        &CreateMessage::new(channel, text("oxicord: REST write check (deleted soon)")),
    )
    .await
    else {
        return Err("stopping: could not send a message".into());
    };
    made.push(first.id);

    if let Some(m) = step(&rest, delay, "get", &GetMessage::new(channel, first.id)).await {
        println!("    content: {:?}", m.content);
    }

    let edit = EditMessage {
        content: Nullable::Value("oxicord: REST write check (edited)".into()),
        ..EditMessage::default()
    };
    if let Some(m) = step(
        &rest,
        delay,
        "edit",
        &UpdateMessage::new(channel, first.id, edit),
    )
    .await
    {
        println!(
            "    content: {:?} edited at: {:?}",
            m.content, m.edited_timestamp
        );
    }

    let reply = model::CreateMessage {
        message_reference: Some(MessageReference {
            message_id: Some(first.id),
            ..MessageReference::default()
        }),
        ..text("oxicord: reply check")
    };
    if let Some(m) = step(&rest, delay, "reply", &CreateMessage::new(channel, reply)).await {
        made.push(m.id);
    }

    let file = File::new("oxicord-check.txt", "oxicord file attachment check\n")
        .content_type("text/plain");
    let with_file = CreateMessage::new(channel, text("oxicord: file check")).files(vec![file]);
    if let Some(m) = step(&rest, delay, "send with a file", &with_file).await {
        println!(
            "    attachments: {:?}",
            m.attachments
                .iter()
                .map(|a| &a.filename)
                .collect::<Vec<_>>()
        );
        made.push(m.id);
    }

    step(
        &rest,
        delay,
        "add reaction",
        &AddMyMessageReaction::new(channel, first.id, "👍".into()),
    )
    .await;
    if let Some(users) = step(
        &rest,
        delay,
        "list reactions",
        &ListMessageReactionsByEmoji::new(channel, first.id, "👍".into()),
    )
    .await
    {
        println!(
            "    {:?}",
            users.iter().map(|u| &u.username).collect::<Vec<_>>()
        );
    }
    step(
        &rest,
        delay,
        "remove reaction",
        &DeleteMyMessageReaction::new(channel, first.id, "👍".into()),
    )
    .await;

    step(
        &rest,
        delay,
        "pin",
        &CreatePin::new(channel, first.id).reason("oxicord check"),
    )
    .await;
    if let Some(pins) = step(&rest, delay, "list pins", &ListPins::new(channel)).await {
        println!(
            "    {} pins (has more: {})",
            pins.items.len(),
            pins.has_more
        );
    }
    step(&rest, delay, "unpin", &DeletePin::new(channel, first.id)).await;

    let thread = CreateThread {
        name: "oxicord check".into(),
        ..CreateThread::default()
    };
    if let Some(t) = step(
        &rest,
        delay,
        "create thread from message",
        &CreateThreadFromMessage::new(channel, first.id, thread),
    )
    .await
    {
        step(
            &rest,
            delay,
            "send in thread",
            &CreateMessage::new(t.id, text("oxicord: in a thread")),
        )
        .await;
        step(&rest, delay, "delete thread", &DeleteChannel::new(t.id)).await;
    }

    if let Some(list) = step(
        &rest,
        delay,
        "recent messages",
        &ListMessages::new(channel).limit(5),
    )
    .await
    {
        let list = list.unwrap_or_default();
        println!("    {} messages", list.len());
        // Pinning leaves a "pinned a message" notice (a system message), so delete it too
        made.extend(
            list.iter()
                .filter(|m| {
                    m.kind == MessageType::ChannelPinnedMessage
                        && m.message_reference.as_ref().and_then(|r| r.message_id) == Some(first.id)
                })
                .map(|m| m.id),
        );
    }

    // Bulk delete all but the first message, and delete the first message on its own
    let rest_ids: Vec<MessageId> = made.iter().copied().filter(|id| *id != first.id).collect();
    if rest_ids.len() >= 2 {
        step(
            &rest,
            delay,
            "bulk delete",
            &BulkDeleteMessages::new(channel, BulkDeleteMessageIds { messages: rest_ids })
                .reason("oxicord check"),
        )
        .await;
    } else {
        for id in rest_ids {
            step(&rest, delay, "delete", &DeleteMessage::new(channel, id)).await;
        }
    }
    step(
        &rest,
        delay,
        "delete",
        &DeleteMessage::new(channel, first.id),
    )
    .await;
    Ok(())
}
