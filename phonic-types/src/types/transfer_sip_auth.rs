pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// SIP digest authentication credentials for a SIP transfer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TransferSipAuth {
    /// The SIP digest auth username.
    #[serde(default)]
    pub username: String,
    /// The SIP digest auth password.
    #[serde(default)]
    pub password: String,
}

impl TransferSipAuth {
    pub fn builder() -> TransferSipAuthBuilder {
        <TransferSipAuthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSipAuthBuilder {
    username: Option<String>,
    password: Option<String>,
}

impl TransferSipAuthBuilder {
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TransferSipAuth`].
    /// This method will fail if any of the following fields are not set:
    /// - [`username`](TransferSipAuthBuilder::username)
    /// - [`password`](TransferSipAuthBuilder::password)
    pub fn build(self) -> Result<TransferSipAuth, BuildError> {
        Ok(TransferSipAuth {
            username: self.username.ok_or_else(|| BuildError::missing_field("username"))?,
            password: self.password.ok_or_else(|| BuildError::missing_field("password"))?,
        })
    }
}
