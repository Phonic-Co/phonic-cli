pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ConversationControlToolDefinition {
        String(String),

        BuiltInToolDefinition(BuiltInToolDefinition),

        InlineWebSocketTool(InlineWebSocketTool),
}

impl ConversationControlToolDefinition {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_built_in_tool_definition(&self) -> bool {
        matches!(self, Self::BuiltInToolDefinition(_))
    }

    pub fn is_inline_web_socket_tool(&self) -> bool {
        matches!(self, Self::InlineWebSocketTool(_))
    }


    pub fn as_string(&self) -> Option<&str> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_built_in_tool_definition(&self) -> Option<&BuiltInToolDefinition> {
        match self {
                    Self::BuiltInToolDefinition(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_built_in_tool_definition(self) -> Option<BuiltInToolDefinition> {
        match self {
                    Self::BuiltInToolDefinition(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_inline_web_socket_tool(&self) -> Option<&InlineWebSocketTool> {
        match self {
                    Self::InlineWebSocketTool(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_inline_web_socket_tool(self) -> Option<InlineWebSocketTool> {
        match self {
                    Self::InlineWebSocketTool(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for ConversationControlToolDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => write!(f, "{}", value),
            Self::BuiltInToolDefinition(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::InlineWebSocketTool(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
