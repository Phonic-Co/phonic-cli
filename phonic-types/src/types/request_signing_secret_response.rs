pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RequestSigningSecretResponse {
    /// Secret used to sign requests Phonic sends to configuration endpoints and webhook tools, in the Standard Webhooks format (`whsec_` followed by a base64-encoded key). Pass it to a Standard Webhooks or Svix verifier.
    #[serde(default)]
    pub request_signing_secret: String,
}

impl RequestSigningSecretResponse {
    pub fn builder() -> RequestSigningSecretResponseBuilder {
        <RequestSigningSecretResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RequestSigningSecretResponseBuilder {
    request_signing_secret: Option<String>,
}

impl RequestSigningSecretResponseBuilder {
    pub fn request_signing_secret(mut self, value: impl Into<String>) -> Self {
        self.request_signing_secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RequestSigningSecretResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request_signing_secret`](RequestSigningSecretResponseBuilder::request_signing_secret)
    pub fn build(self) -> Result<RequestSigningSecretResponse, BuildError> {
        Ok(RequestSigningSecretResponse {
            request_signing_secret: self.request_signing_secret.ok_or_else(|| BuildError::missing_field("request_signing_secret"))?,
        })
    }
}
