pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The integration action behind the tool. Only present for integration tool calls.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConversationItemToolCallsItemIntegration {
    /// The integration's app slug.
    #[serde(default)]
    pub app_slug: String,
    /// The name of the integration action that was called.
    #[serde(default)]
    pub action_name: String,
}

impl ConversationItemToolCallsItemIntegration {
    pub fn builder() -> ConversationItemToolCallsItemIntegrationBuilder {
        <ConversationItemToolCallsItemIntegrationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConversationItemToolCallsItemIntegrationBuilder {
    app_slug: Option<String>,
    action_name: Option<String>,
}

impl ConversationItemToolCallsItemIntegrationBuilder {
    pub fn app_slug(mut self, value: impl Into<String>) -> Self {
        self.app_slug = Some(value.into());
        self
    }

    pub fn action_name(mut self, value: impl Into<String>) -> Self {
        self.action_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConversationItemToolCallsItemIntegration`].
    /// This method will fail if any of the following fields are not set:
    /// - [`app_slug`](ConversationItemToolCallsItemIntegrationBuilder::app_slug)
    /// - [`action_name`](ConversationItemToolCallsItemIntegrationBuilder::action_name)
    pub fn build(self) -> Result<ConversationItemToolCallsItemIntegration, BuildError> {
        Ok(ConversationItemToolCallsItemIntegration {
            app_slug: self.app_slug.ok_or_else(|| BuildError::missing_field("app_slug"))?,
            action_name: self.action_name.ok_or_else(|| BuildError::missing_field("action_name"))?,
        })
    }
}
