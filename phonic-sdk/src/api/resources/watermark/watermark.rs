use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct WatermarkClient {
    pub http_client: HttpClient,
}

impl WatermarkClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Checks whether an audio or video file contains Phonic's inaudible
    /// watermark. Agents embed the watermark in the audio they generate when
    /// `enable_watermarking` is `true`.
    ///
    /// Send the file as the raw request body with a `Content-Length` header.
    /// Files can be up to 100 MB, about 35 minutes of 24 kHz mono WAV. A long
    /// recording can take a few minutes to check.
    ///
    /// Limited to 1 request per second per workspace.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn detect(
        &self,
        request: &Vec<u8>,
        options: Option<RequestOptions>,
    ) -> Result<WatermarkDetectionResult, ApiError> {
        self.http_client
            .execute_bytes_request(
                Method::POST,
                "watermark/detect",
                Some(request.to_vec()),
                None,
                options,
            )
            .await
    }
}
