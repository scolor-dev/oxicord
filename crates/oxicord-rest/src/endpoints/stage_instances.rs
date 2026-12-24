//! Stage instances.

use oxicord_model::{self as model, ChannelId, EditStageInstance, StageInstance};

use crate::route::route;
use crate::{Body, Request, Route};

/// `POST /stage-instances`: Starts a stage instance (requires being a stage moderator).
#[derive(Debug, Clone)]
pub struct CreateStageInstance {
    pub body: model::CreateStageInstance,
    pub reason: Option<String>,
}

impl CreateStageInstance {
    #[must_use]
    pub fn new(body: model::CreateStageInstance) -> Self {
        Self { body, reason: None }
    }
}

audit_log_reason!(CreateStageInstance);

impl Request for CreateStageInstance {
    type Response = StageInstance;

    fn route(&self) -> Route {
        route!(POST "/stage-instances")
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `GET /stage-instances/{channel_id}`: Gets the stage instance open in a stage channel.
#[derive(Debug, Clone, Copy)]
pub struct GetStageInstance {
    pub channel_id: ChannelId,
}

impl GetStageInstance {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self { channel_id }
    }
}

impl Request for GetStageInstance {
    type Response = StageInstance;

    fn route(&self) -> Route {
        route!(GET "/stage-instances/{channel_id}", channel_id = self.channel_id)
    }
}

/// `PATCH /stage-instances/{channel_id}`: Updates a stage instance's topic and privacy level.
#[derive(Debug, Clone)]
pub struct UpdateStageInstance {
    pub channel_id: ChannelId,
    pub body: EditStageInstance,
    pub reason: Option<String>,
}

impl UpdateStageInstance {
    #[must_use]
    pub fn new(channel_id: ChannelId, body: EditStageInstance) -> Self {
        Self {
            channel_id,
            body,
            reason: None,
        }
    }
}

audit_log_reason!(UpdateStageInstance);

impl Request for UpdateStageInstance {
    type Response = StageInstance;

    fn route(&self) -> Route {
        route!(PATCH "/stage-instances/{channel_id}", channel_id = self.channel_id)
    }

    fn body(&self) -> Result<Body, serde_json::Error> {
        Body::json(&self.body)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}

/// `DELETE /stage-instances/{channel_id}`: Ends a stage instance.
#[derive(Debug, Clone)]
pub struct DeleteStageInstance {
    pub channel_id: ChannelId,
    pub reason: Option<String>,
}

impl DeleteStageInstance {
    #[must_use]
    pub fn new(channel_id: ChannelId) -> Self {
        Self {
            channel_id,
            reason: None,
        }
    }
}

audit_log_reason!(DeleteStageInstance);

impl Request for DeleteStageInstance {
    type Response = ();

    fn route(&self) -> Route {
        route!(DELETE "/stage-instances/{channel_id}", channel_id = self.channel_id)
    }

    fn audit_log_reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }
}
