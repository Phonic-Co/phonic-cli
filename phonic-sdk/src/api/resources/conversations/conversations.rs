use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct ConversationsClient {
    pub http_client: HttpClient,
}

impl ConversationsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns conversations with optional filtering. Each item is the full conversation object returned by [Get conversation](/api-reference/conversations/get), including transcripts, `system_prompt` and `items`.
    ///
    /// # Arguments
    ///
    /// * `project` - The name of the project to list conversations for.
    /// * `external_id` - Filter by external ID to get a specific conversation.
    /// * `duration_min` - Minimum duration in seconds.
    /// * `duration_max` - Maximum duration in seconds.
    /// * `started_at_min` - Only return conversations that started at or after this time. Accepts a UTC date (`2025-04-17`) or a UTC date-time with milliseconds (`2025-04-17T02:48:52.708Z`). UTC offsets are not supported.
    /// * `started_at_max` - Only return conversations that started at or before this time. Accepts a UTC date (`2025-04-17`, meaning midnight at the start of that day) or a UTC date-time with milliseconds (`2025-04-17T02:48:52.708Z`). UTC offsets are not supported.
    /// * `before` - Cursor for backward pagination. Use a conversation ID from `pagination.prev_cursor` to fetch the previous page of conversations. Cannot be used with `after`.
    /// * `after` - Cursor for forward pagination. Use a conversation ID from `pagination.next_cursor` to fetch the next page of conversations. Cannot be used with `before`.
    /// * `limit` - Maximum number of conversations to return per page.
    /// * `audio_container` - Format of the presigned `audio_url` in each conversation in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list(
        &self,
        request: &ConversationsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsListResponse, ApiError> {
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
                "conversations",
                None,
                QueryBuilder::new()
                    .string("project", request.project.clone())
                    .string("external_id", request.external_id.clone())
                    .int("duration_min", request.duration_min.clone())
                    .int("duration_max", request.duration_max.clone())
                    .string("started_at_min", request.started_at_min.clone())
                    .string("started_at_max", request.started_at_max.clone())
                    .string("before", request.before.clone())
                    .string("after", request.after.clone())
                    .int("limit", request.limit.clone())
                    .serialize("audio_container", request.audio_container.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns a conversation by ID.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to get.
    /// * `audio_container` - Format of the presigned `audio_url` in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        id: &str,
        request: &ConversationsGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsGetResponse, ApiError> {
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
                &format!("conversations/{}", id),
                None,
                QueryBuilder::new()
                    .serialize("audio_container", request.audio_container.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Deletes a conversation, scheduling its transcripts and audio recordings for deletion. The conversation must have ended.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to delete.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn delete(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsDeleteResponse, ApiError> {
        let base_url = self
            .http_client
            .config()
            .environment
            .as_ref()
            .map_or(self.http_client.base_url(), |env| env.base_url());
        self.http_client
            .execute_request_with_base_url(
                base_url,
                Method::DELETE,
                &format!("conversations/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Cancels an active conversation.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to cancel.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn cancel(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsCancelResponse, ApiError> {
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
                &format!("conversations/{}/cancel", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Sends a control message into an active conversation — the same five control
    /// messages supported on the STS WebSocket (`add_system_message`, `generate_reply`,
    /// `say`, `update_system_prompt`, and `update_tools_subset`). Works for WebSocket,
    /// phone, and SIP calls alike.
    ///
    /// The endpoint waits up to 5 seconds for the running call to apply or reject the
    /// message.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the active conversation to send the control message to.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn control(
        &self,
        id: &str,
        request: &ConversationControlMessage,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsControlResponse, ApiError> {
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
                &format!("conversations/{}/control", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns an analysis of the specified conversation.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to analyze.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_analysis(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsGetAnalysisResponse, ApiError> {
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
                &format!("conversations/{}/analysis", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns all extractions for a conversation.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to get extractions for.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_extractions(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsListExtractionsResponse, ApiError> {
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
                &format!("conversations/{}/extractions", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Extracts data from a conversation using a schema.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to extract data from.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn extract_data(
        &self,
        id: &str,
        request: &ExtractDataRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsExtractDataResponse, ApiError> {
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
                &format!("conversations/{}/extractions", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns all evaluations for a conversation.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to get evaluations for.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_evaluations(
        &self,
        id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsListEvaluationsResponse, ApiError> {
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
                &format!("conversations/{}/evals", id),
                None,
                None,
                options,
            )
            .await
    }

    /// Evaluates a conversation using an evaluation prompt.
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to evaluate.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn evaluate(
        &self,
        id: &str,
        request: &EvaluateConversationRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsEvaluateResponse, ApiError> {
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
                &format!("conversations/{}/evals", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Initiates a call to a given phone number using Phonic's Twilio account. To call from your own phone number, use the [SIP outbound call](/api-reference/conversations/sip_outbound_call) endpoint (`/conversations/sip/outbound_call`) as described in the [SIP trunk guide](/docs/phone-numbers/using_custom_phone_numbers).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn outbound_call(
        &self,
        request: &OutboundCallRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsOutboundCallResponse, ApiError> {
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
                "conversations/outbound_call",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Places an outbound voice-agent phone call through the user's SIP trunk using the supplied SIP credentials, caller ID, destination phone number, and conversation configuration. Use only when the user requests a call to that recipient and is authorized to use the trunk and caller ID. With `dry_run` omitted or false, this contacts the recipient and may incur telephony charges; repeating a successful request may place another call. Set `dry_run` to true to validate setup without placing a call. A dry run does not verify that the recipient can be reached or test call audio.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn sip_outbound_call(
        &self,
        request: &ConversationsSipOutboundCallRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsSipOutboundCallResponse, ApiError> {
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
                "conversations/sip/outbound_call",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Replays an ended conversation by re-running its recorded audio through an
    /// agent. Requires API key or access token authentication. The conversation must
    /// have audio recordings available and an associated agent (or one specified in
    /// the request body).
    ///
    /// # Arguments
    ///
    /// * `id` - The ID of the conversation to replay.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn replay(
        &self,
        id: &str,
        request: &ReplayConversationRequest,
        options: Option<RequestOptions>,
    ) -> Result<ConversationsReplayResponse, ApiError> {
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
                &format!("conversations/{}/replay", id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
