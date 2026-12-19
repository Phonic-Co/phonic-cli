use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct WorkspaceClient {
    pub http_client: HttpClient,
}

impl WorkspaceClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns information about the workspace. An API key must have workspace access.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceGetResponse, ApiError> {
        let base_url = self
            .http_client
            .config()
            .environment
            .as_ref()
            .map_or(self.http_client.base_url(), |env| env.base_url());
        self.http_client
            .execute_request_with_base_url(base_url, Method::GET, "workspace", None, None, options)
            .await
    }

    /// Updates the workspace. An API key must have workspace access.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update(
        &self,
        request: &UpdateWorkspaceRequest,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceUpdateResponse, ApiError> {
        let base_url = self
            .http_client
            .config()
            .environment
            .as_ref()
            .map_or(self.http_client.base_url(), |env| env.base_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::PATCH,
                "workspace",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the workspace's request signing secret. Phonic signs the
    /// requests it sends to configuration endpoints and webhook tools with
    /// this secret using the Standard Webhooks scheme (`webhook-id`,
    /// `webhook-timestamp` and `webhook-signature` headers), so you can
    /// verify they came from Phonic.
    ///
    /// Requires an API key with workspace access and no project
    /// restriction, or an access token.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_request_signing_secret(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<RequestSigningSecretResponse, ApiError> {
        let base_url = self
            .http_client
            .config()
            .environment
            .as_ref()
            .map_or(self.http_client.base_url(), |env| env.base_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::GET,
                "workspace/request-signing-secret",
                None,
                None,
                options,
            )
            .await
    }

    /// Generates a new request signing secret for the workspace and returns
    /// it. The previous secret stops working immediately, so requests signed
    /// with it no longer verify.
    ///
    /// Requires an API key with workspace access and no project
    /// restriction, or an access token with the `*:manage` permission.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn rotate_request_signing_secret(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<RequestSigningSecretResponse, ApiError> {
        let base_url = self
            .http_client
            .config()
            .environment
            .as_ref()
            .map_or(self.http_client.base_url(), |env| env.base_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::POST,
                "workspace/request-signing-secret/rotate",
                None,
                None,
                options,
            )
            .await
    }
}
