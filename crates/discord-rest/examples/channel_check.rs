//! 本物のトークンで、テキストチャンネルへの書き込み系の REST を一通り試す。
//!
//!     DISCORD_TOKEN=... CHANNEL_ID=... cargo run -p discord-rest --example channel_check
//!
//! `STEP_DELAY` (秒) を付けると、手順ごとにその秒数だけ止まる (Discord の画面で見ながら追うとき)。
//!
//! 送信・入力中の表示・取得・編集・返信・ファイル付きの送信・リアクション・ピン留め・
//! スレッド・まとめて削除・削除を順に試し、手順ごとに結果を表示する。
//! 作ったメッセージ・スレッド・ピン留めのお知らせは最後に消す (チャンネルには何も残さない)。

use std::fmt::Debug;

use discord_model::{
    BulkDeleteMessageIds, ChannelId, CreateMessage, CreateThread, EditMessage, MessageId,
    MessageReference, MessageType, Nullable,
};
use discord_rest::endpoints::{
    AddMyMessageReaction, BulkDeleteMessages, CreateMessage as SendMessage, CreatePin,
    CreateThreadFromMessage, DeleteChannel, DeleteMessage, DeleteMyMessageReaction, DeletePin,
    GetMessage, ListMessageReactionsByEmoji, ListMessages, ListPins, TriggerTypingIndicator,
    UpdateMessage,
};
use discord_rest::{File, Request, Rest};

/// 1 つの手順を送って、結果を表示する。失敗しても次の手順に進む。
async fn step<R>(rest: &Rest, label: &str, request: &R) -> Option<R::Response>
where
    R: Request + Sync,
    R::Response: Debug,
{
    if let Some(delay) = std::env::var("STEP_DELAY")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
    {
        tokio::time::sleep(std::time::Duration::from_secs_f64(delay)).await;
    }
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

fn text(content: &str) -> CreateMessage {
    CreateMessage {
        content: Some(content.into()),
        ..CreateMessage::default()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("DISCORD_TOKEN")?;
    let channel: ChannelId = std::env::var("CHANNEL_ID")?.parse()?;
    let rest = Rest::new(&token)?;
    let mut made: Vec<MessageId> = Vec::new();

    step(&rest, "入力中の表示", &TriggerTypingIndicator::new(channel)).await;

    let Some(first) = step(
        &rest,
        "送信",
        &SendMessage::new(channel, text("rikka: REST の書き込みの確認 (すぐ消えます)")),
    )
    .await
    else {
        return Err("送信できなかったので止める".into());
    };
    made.push(first.id);

    if let Some(m) = step(&rest, "取得", &GetMessage::new(channel, first.id)).await {
        println!("    内容: {:?}", m.content);
    }

    let edit = EditMessage {
        content: Nullable::Value("rikka: REST の書き込みの確認 (編集済み)".into()),
        ..EditMessage::default()
    };
    if let Some(m) = step(&rest, "編集", &UpdateMessage::new(channel, first.id, edit)).await {
        println!(
            "    内容: {:?} 編集時刻: {:?}",
            m.content, m.edited_timestamp
        );
    }

    let reply = CreateMessage {
        message_reference: Some(MessageReference {
            message_id: Some(first.id),
            ..MessageReference::default()
        }),
        ..text("rikka: 返信の確認")
    };
    if let Some(m) = step(&rest, "返信", &SendMessage::new(channel, reply)).await {
        made.push(m.id);
    }

    let file = File::new("rikka-check.txt", "rikka のファイル添付の確認\n")
        .with_content_type("text/plain");
    let with_file = SendMessage::new(channel, text("rikka: ファイル付きの確認")).files(vec![file]);
    if let Some(m) = step(&rest, "ファイル付きの送信", &with_file).await {
        println!(
            "    添付: {:?}",
            m.attachments
                .iter()
                .map(|a| &a.filename)
                .collect::<Vec<_>>()
        );
        made.push(m.id);
    }

    step(
        &rest,
        "リアクションを付ける",
        &AddMyMessageReaction::new(channel, first.id, "👍".into()),
    )
    .await;
    if let Some(users) = step(
        &rest,
        "リアクションした人",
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
        "リアクションを外す",
        &DeleteMyMessageReaction::new(channel, first.id, "👍".into()),
    )
    .await;

    step(
        &rest,
        "ピン留め",
        &CreatePin::new(channel, first.id).reason("rikka の動作確認"),
    )
    .await;
    if let Some(pins) = step(&rest, "ピン留めの一覧", &ListPins::new(channel)).await {
        println!("    {} 件 (続きあり: {})", pins.items.len(), pins.has_more);
    }
    step(&rest, "ピン留めを外す", &DeletePin::new(channel, first.id)).await;

    let thread = CreateThread {
        name: "rikka の動作確認".into(),
        ..CreateThread::default()
    };
    if let Some(t) = step(
        &rest,
        "メッセージからスレッドを作る",
        &CreateThreadFromMessage::new(channel, first.id, thread),
    )
    .await
    {
        step(
            &rest,
            "スレッドに送信",
            &SendMessage::new(t.id, text("rikka: スレッドの中")),
        )
        .await;
        step(&rest, "スレッドを消す", &DeleteChannel::new(t.id)).await;
    }

    if let Some(list) = step(
        &rest,
        "最近のメッセージ",
        &ListMessages::new(channel).limit(5),
    )
    .await
    {
        let list = list.unwrap_or_default();
        println!("    {} 件", list.len());
        // ピン留めすると「ピン留めしました」のお知らせ (システムのメッセージ) が残るので、一緒に消す
        made.extend(
            list.iter()
                .filter(|m| {
                    m.kind == MessageType::ChannelPinnedMessage
                        && m.message_reference.as_ref().and_then(|r| r.message_id) == Some(first.id)
                })
                .map(|m| m.id),
        );
    }

    // 最初のメッセージ以外をまとめて消し、最初のメッセージは 1 つずつ消す
    let rest_ids: Vec<MessageId> = made.iter().copied().filter(|id| *id != first.id).collect();
    if rest_ids.len() >= 2 {
        step(
            &rest,
            "まとめて削除",
            &BulkDeleteMessages::new(channel, BulkDeleteMessageIds { messages: rest_ids })
                .reason("rikka の動作確認"),
        )
        .await;
    } else {
        for id in rest_ids {
            step(&rest, "削除", &DeleteMessage::new(channel, id)).await;
        }
    }
    step(&rest, "削除", &DeleteMessage::new(channel, first.id)).await;
    Ok(())
}
