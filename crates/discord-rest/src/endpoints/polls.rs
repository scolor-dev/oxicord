//! 投票。

use discord_model::{ChannelId, Message, MessageId, PollAnswerVoters, UserId};

use crate::route::route;
use crate::{Query, Request, Route};

/// `GET /channels/{channel_id}/polls/{message_id}/answers/{answer_id}`: 投票の答えに入れた人。
#[derive(Debug, Clone, Copy)]
pub struct GetAnswerVoters {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    /// 答えの番号 (1 から)。
    pub answer_id: u32,
    /// このユーザーより後。
    pub after: Option<UserId>,
    /// 数 (1-100。既定は 25)。
    pub limit: Option<u32>,
}

impl GetAnswerVoters {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId, answer_id: u32) -> Self {
        Self {
            channel_id,
            message_id,
            answer_id,
            after: None,
            limit: None,
        }
    }
}

optional_setters!(GetAnswerVoters {
    after: UserId,
    limit: u32,
});

impl Request for GetAnswerVoters {
    type Response = PollAnswerVoters;

    fn route(&self) -> Route {
        route!(
            GET "/channels/{channel_id}/polls/{message_id}/answers/{answer_id}",
            channel_id = self.channel_id,
            message_id = self.message_id,
            answer_id = self.answer_id,
        )
    }

    fn query(&self, query: &mut Query) {
        query.push("after", &self.after);
        query.push("limit", &self.limit);
    }
}

/// `POST /channels/{channel_id}/polls/{message_id}/expire`: 自分の投票をすぐに締め切る。
#[derive(Debug, Clone, Copy)]
pub struct PollExpire {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
}

impl PollExpire {
    #[must_use]
    pub fn new(channel_id: ChannelId, message_id: MessageId) -> Self {
        Self {
            channel_id,
            message_id,
        }
    }
}

impl Request for PollExpire {
    type Response = Message;

    fn route(&self) -> Route {
        route!(
            POST "/channels/{channel_id}/polls/{message_id}/expire",
            channel_id = self.channel_id,
            message_id = self.message_id,
        )
    }
}
