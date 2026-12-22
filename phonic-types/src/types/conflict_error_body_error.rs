pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ConflictErrorBodyError {
    /// Error message
    #[serde(default)]
    pub message: String,
    /// Error code
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub data: ConflictErrorBodyErrorData,
}

impl ConflictErrorBodyError {
    pub fn builder() -> ConflictErrorBodyErrorBuilder {
        <ConflictErrorBodyErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConflictErrorBodyErrorBuilder {
    message: Option<String>,
    code: Option<String>,
    data: Option<ConflictErrorBodyErrorData>,
}

impl ConflictErrorBodyErrorBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn data(mut self, value: ConflictErrorBodyErrorData) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConflictErrorBodyError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](ConflictErrorBodyErrorBuilder::message)
    /// - [`code`](ConflictErrorBodyErrorBuilder::code)
    /// - [`data`](ConflictErrorBodyErrorBuilder::data)
    pub fn build(self) -> Result<ConflictErrorBodyError, BuildError> {
        Ok(ConflictErrorBodyError {
            message: self.message.ok_or_else(|| BuildError::missing_field("message"))?,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
