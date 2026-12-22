pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A SIP destination to transfer calls to, used instead of a phone number.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TransferSip {
    /// The SIP URI to transfer calls to, in the form `sip:user@host[:port][;transport=udp|tcp|tls]` or `sips:user@host[:port]`. `transport` is the only URI parameter allowed.
    #[serde(default)]
    pub uri: String,
    /// Custom SIP headers to send with the transfer. Header names must start with `X-`, and values cannot contain line breaks. Headers require a bridged transfer (keep_listening true, or DTMF set), since a SIP REFER transfer can't carry them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    /// Digest credentials to answer the transfer target's authentication challenge on the INVITE. Auth requires a bridged transfer (keep_listening true, or static DTMF with dynamic_dtmf false), since a SIP REFER transfer can't carry it. Agent-chosen DTMF doesn't count because the agent can choose no digits. Updating `sip` without `auth` clears stored credentials.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<TransferSipAuth>,
}

impl TransferSip {
    pub fn builder() -> TransferSipBuilder {
        <TransferSipBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TransferSipBuilder {
    uri: Option<String>,
    headers: Option<HashMap<String, String>>,
    auth: Option<TransferSipAuth>,
}

impl TransferSipBuilder {
    pub fn uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }

    pub fn headers(mut self, value: HashMap<String, String>) -> Self {
        self.headers = Some(value);
        self
    }

    pub fn auth(mut self, value: TransferSipAuth) -> Self {
        self.auth = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TransferSip`].
    /// This method will fail if any of the following fields are not set:
    /// - [`uri`](TransferSipBuilder::uri)
    pub fn build(self) -> Result<TransferSip, BuildError> {
        Ok(TransferSip {
            uri: self.uri.ok_or_else(|| BuildError::missing_field("uri"))?,
            headers: self.headers,
            auth: self.auth,
        })
    }
}
