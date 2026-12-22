pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConversationsControlResponse {
    /// Whether the control message was applied by the running conversation.
    #[serde(default)]
    pub success: bool,
}

impl ConversationsControlResponse {
    pub fn builder() -> ConversationsControlResponseBuilder {
        <ConversationsControlResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConversationsControlResponseBuilder {
    success: Option<bool>,
}

impl ConversationsControlResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConversationsControlResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](ConversationsControlResponseBuilder::success)
    pub fn build(self) -> Result<ConversationsControlResponse, BuildError> {
        Ok(ConversationsControlResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
