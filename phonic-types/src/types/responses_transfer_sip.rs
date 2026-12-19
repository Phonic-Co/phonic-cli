pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A SIP destination to transfer calls to, used instead of a phone number.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResponsesTransferSip {
    /// The SIP URI to transfer calls to, in the form `sip:user@host[:port][;transport=udp|tcp|tls]` or `sips:user@host[:port]`.
    #[serde(default)]
    pub uri: String,
    /// Custom SIP headers to send with the transfer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

impl ResponsesTransferSip {
    pub fn builder() -> ResponsesTransferSipBuilder {
        <ResponsesTransferSipBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResponsesTransferSipBuilder {
    uri: Option<String>,
    headers: Option<HashMap<String, String>>,
}

impl ResponsesTransferSipBuilder {
    pub fn uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }

    pub fn headers(mut self, value: HashMap<String, String>) -> Self {
        self.headers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResponsesTransferSip`].
    /// This method will fail if any of the following fields are not set:
    /// - [`uri`](ResponsesTransferSipBuilder::uri)
    pub fn build(self) -> Result<ResponsesTransferSip, BuildError> {
        Ok(ResponsesTransferSip {
            uri: self.uri.ok_or_else(|| BuildError::missing_field("uri"))?,
            headers: self.headers,
        })
    }
}
