pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ConversationControlMessage {
        #[serde(rename = "add_system_message")]
        #[non_exhaustive]
        AddSystemMessage {
            #[serde(default)]
            system_message: String,
        },

        #[serde(rename = "generate_reply")]
        #[non_exhaustive]
        GenerateReply {
            #[serde(skip_serializing_if = "Option::is_none")]
            system_message: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            user_message: Option<String>,
        },

        #[serde(rename = "say")]
        #[non_exhaustive]
        Say {
            #[serde(default)]
            text: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            interruptible: Option<bool>,
        },

        #[serde(rename = "update_system_prompt")]
        #[non_exhaustive]
        UpdateSystemPrompt {
            #[serde(default)]
            system_prompt: String,
        },

        #[serde(rename = "update_tools_subset")]
        #[non_exhaustive]
        UpdateToolsSubset {
            #[serde(default)]
            tools: Vec<ConversationControlToolDefinition>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl ConversationControlMessage {
    pub fn add_system_message(system_message: String) -> Self {
        Self::AddSystemMessage { system_message }
    }

    pub fn generate_reply() -> Self {
        Self::GenerateReply { system_message: None, user_message: None }
    }

    pub fn say(text: String) -> Self {
        Self::Say { text, interruptible: None }
    }

    pub fn update_system_prompt(system_prompt: String) -> Self {
        Self::UpdateSystemPrompt { system_prompt }
    }

    pub fn update_tools_subset(tools: Vec<ConversationControlToolDefinition>) -> Self {
        Self::UpdateToolsSubset { tools }
    }

    pub fn generate_reply_with_system_message(system_message: String, user_message: Option<String>) -> Self {
        Self::GenerateReply { system_message: Some(system_message), user_message }
    }

    pub fn generate_reply_with_user_message(system_message: Option<String>, user_message: String) -> Self {
        Self::GenerateReply { system_message, user_message: Some(user_message) }
    }

    pub fn say_with_interruptible(text: String, interruptible: bool) -> Self {
        Self::Say { text, interruptible: Some(interruptible) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
