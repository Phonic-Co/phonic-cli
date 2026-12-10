pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateToolRequest {
    /// The name of the tool. Must be snake_case and unique within the organization.
    #[serde(default)]
    pub name: String,
    /// A description of what the tool does.
    #[serde(default)]
    pub description: String,
    /// The type of tool. Each type accepts only its own fields, and a field from another type is rejected with a 400 error. Most execution flags are for custom_webhook and custom_websocket tools only. built_in_transfer_to_agent accepts only require_speech_before_tool_call, built_in_transfer_to_phone_number accepts require_speech_before_tool_call and uninterruptible, and the built_in_natural_conversation_ending, built_in_keypad_input, and built_in_choose_not_to_respond types accept none of them. Leave out any field your type doesn't accept; the field's presence is rejected, so sending it as false or null also fails. See [which tool types accept each flag](https://docs.phonic.ai/docs/build/tools/how_tools_execute#which-tool-types-accept-each-flag).
    pub r#type: CreateToolRequestType,
    /// Mode of operation. Only custom_webhook and custom_websocket tools can be async; every other type must be sync. Optional for built_in_natural_conversation_ending, built_in_keypad_input, and built_in_choose_not_to_respond tools, where it defaults to sync.
    pub execution_mode: CreateToolRequestExecutionMode,
    /// The tool's parameters, either as a flat array of parameter definitions or as a raw JSON Schema object (use the object form for nested parameters).
    /// When sending an array:
    /// - For `custom_webhook` tools with POST method, each parameter must include a `location` field.
    /// - For `custom_webhook` tools with GET method, `location` defaults to `"query_string"` if not specified.
    /// - For `custom_websocket`, `built_in_transfer_to_phone_number`, and `built_in_transfer_to_agent` tools, `location` must not be specified.
    /// - `parameter_locations` must not be sent, since placement is carried inline on each parameter.
    /// When sending a JSON Schema object, `custom_webhook` tools supply parameter placement in `parameter_locations` instead.
    /// Tools that cannot have parameters (`custom_context` and the `built_in_*` types) must send an empty array or omit the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<CreateToolRequestParameters>,
    /// Where each top-level parameter is sent in the webhook request, as a map from parameter name to location. Only for `custom_webhook` tools whose `parameters` are a raw JSON Schema object.
    /// Every key must name a top-level parameter. For POST webhooks, every parameter needs an entry. For GET webhooks, entries default to `"query_string"` and `"request_body"` is not allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter_locations: Option<HashMap<String, CreateToolRequestParameterLocationsValue>>,
    /// Required for webhook tools. HTTP method for the webhook endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_method: Option<CreateToolRequestEndpointMethod>,
    /// Required for webhook tools. Must be a publicly routable HTTPS URL without embedded credentials. May contain `{name}` placeholders in the path or query (not the scheme, host, port, or credentials), each filled by a required parameter with location `"url_path"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_url: Option<String>,
    /// Optional headers for webhook tools. Can't include `webhook-id`, `webhook-timestamp`, `webhook-signature`, `svix-id`, `svix-timestamp`, or `svix-signature` (case-insensitive); Phonic sets these to sign requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_headers: Option<HashMap<String, String>>,
    /// Timeout for webhook tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint_timeout_ms: Option<i64>,
    /// Timeout for WebSocket tool responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_output_timeout_ms: Option<i64>,
    /// The E.164 formatted phone number to transfer calls to. Set to null if the agent should determine the phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// A SIP destination to transfer calls to instead of a phone number. Cannot be set together with phone_number, so phone_number must be null when sip is set. Only available for built_in_transfer_to_phone_number tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sip: Option<TransferSip>,
    /// DTMF digits to send after the transfer connects (e.g., "1234"). Defaults to null. Ignored when dynamic_dtmf is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dtmf: Option<String>,
    /// Fixed line the agent speaks into the bridged call once the transfer connects. Defaults to null, meaning no announcement. Must be null when keep_listening is false, since Phonic drops out of the call and has no line to speak it on. Only available for built_in_transfer_to_phone_number tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_transfer_message: Option<String>,
    /// When true, the agent determines the DTMF digits at call time (and may choose to send none); the static dtmf is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dynamic_dtmf: Option<bool>,
    /// When true, Phonic will transfer the call using the agent's phone number. When false, Phonic will transfer the call using the phone number of the party to whom the agent is connected. This is only available for built_in_transfer_to_phone_number tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_agent_phone_number: Option<bool>,
    /// When true, Phonic will listen in and tell the user if the transfer hits voicemail. This is only available for built_in_transfer_to_phone_number tools when use_agent_phone_number is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detect_voicemail: Option<bool>,
    /// When true, Phonic bridges the transfer and stays on the call. When false, Phonic drops out once the transfer connects, which requires use_agent_phone_number and detect_voicemail to be false and post_transfer_message to be null. Without DTMF the call is handed off with a SIP REFER; with DTMF (static or dynamic) Phonic bridges the call to send the digits and then detaches, leaving the two parties connected. Only available for built_in_transfer_to_phone_number tools. Defaults to the value of use_agent_phone_number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_listening: Option<bool>,
    /// What happens when the transfer target does not answer before the ring timeout. `return_to_assistant` hands control back to the agent. `keep_retrying` keeps the caller on the line and re-dials the target until it answers, the caller hangs up, or a retry cap is reached, then returns to the assistant. `keep_retrying` only applies to bridged transfers, so it cannot be used when keep_listening is false. Only available for built_in_transfer_to_phone_number tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_transfer_no_answer: Option<CreateToolRequestOnTransferNoAnswer>,
    /// Array of agent names that the LLM can choose from when transferring. Required for built_in_transfer_to_agent tools. All agents must exist in the same project as the tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents_to_transfer_to: Option<Vec<String>>,
    /// When true, forces the agent to speak before executing the tool. Available for custom_webhook, custom_websocket, custom_context, built_in_transfer_to_phone_number, and built_in_transfer_to_agent tools. The built_in_natural_conversation_ending and built_in_keypad_input types use speech_before_tool_call instead, and built_in_choose_not_to_respond takes neither. Omit it for those three types; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_speech_before_tool_call: Option<bool>,
    /// For built_in_natural_conversation_ending and built_in_keypad_input tools. Whether the agent must speak before calling the tool ("required"), the model decides ("optional"), or the agent must stay silent ("suppressed"). Not used by other tool types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speech_before_tool_call: Option<CreateToolRequestSpeechBeforeToolCall>,
    /// For built_in_choose_not_to_respond tools. Number of seconds to wait after the tool fires before the agent speaks a follow-up if the user stays silent. When null, the agent stays silent (default). Not used by other tool types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub respond_after_sec: Option<f64>,
    /// If true, the agent will wait to finish speaking before executing the tool. This is only available for custom_webhook and custom_websocket tools. Omit it for every other tool type, including built_in_transfer_to_agent and built_in_transfer_to_phone_number; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_for_speech_before_tool_call: Option<bool>,
    /// When true, forbids the agent from speaking after executing the tool. Available for custom_context, custom_webhook and custom_websocket tools. Omit it for every other tool type, including built_in_transfer_to_agent and built_in_transfer_to_phone_number; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forbid_speech_after_tool_call: Option<bool>,
    /// When true, forbids the agent from calling the tool right after it has spoken. Available for custom_webhook and custom_websocket tools. Omit it for every other tool type, including built_in_transfer_to_agent and built_in_transfer_to_phone_number; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forbid_tool_call_after_speech: Option<bool>,
    /// When true, allows the agent to chain and execute other tools after executing the tool. Available for custom_context, custom_webhook and custom_websocket tools. Omit it for every other tool type, including built_in_transfer_to_agent and built_in_transfer_to_phone_number; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_tool_chaining: Option<bool>,
    /// The agent doesn't typically wait for the response of async tools. When true, makes the agent wait for a response, not call other tools and inform the user of the result. Only available for async custom_webhook and custom_websocket tools, and cannot be combined with allow_tool_chaining set to true. Omit it for every other tool type, including built_in_transfer_to_agent and built_in_transfer_to_phone_number; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_for_response: Option<bool>,
    /// When true, caller speech cannot interrupt the assistant while the tool call is running. Available for sync custom_webhook, sync custom_websocket, and built_in_transfer_to_phone_number tools. Defaults to true for phone transfers and false for custom tools. Prevents caller interruptions during the transfer, including the preceding announcement once protection is active. Omit it for every other tool type, including built_in_transfer_to_agent; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uninterruptible: Option<bool>,
    /// When true, the agent can call the tool while the user is still speaking. Only available for custom_webhook, custom_websocket, and custom_context tools. Omit it for every other tool type, including built_in_transfer_to_agent and built_in_transfer_to_phone_number; sending it, even as false, returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_run_during_user_speech: Option<bool>,
    /// The static context returned to the agent. Required for custom_context tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// The name of the project to create the tool in.
    #[serde(skip)]
    pub project: Option<String>,
}

impl CreateToolRequest {
    pub fn builder() -> CreateToolRequestBuilder {
        <CreateToolRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateToolRequestBuilder {
    name: Option<String>,
    description: Option<String>,
    r#type: Option<CreateToolRequestType>,
    execution_mode: Option<CreateToolRequestExecutionMode>,
    parameters: Option<CreateToolRequestParameters>,
    parameter_locations: Option<HashMap<String, CreateToolRequestParameterLocationsValue>>,
    endpoint_method: Option<CreateToolRequestEndpointMethod>,
    endpoint_url: Option<String>,
    endpoint_headers: Option<HashMap<String, String>>,
    endpoint_timeout_ms: Option<i64>,
    tool_call_output_timeout_ms: Option<i64>,
    phone_number: Option<String>,
    sip: Option<TransferSip>,
    dtmf: Option<String>,
    post_transfer_message: Option<String>,
    dynamic_dtmf: Option<bool>,
    use_agent_phone_number: Option<bool>,
    detect_voicemail: Option<bool>,
    keep_listening: Option<bool>,
    on_transfer_no_answer: Option<CreateToolRequestOnTransferNoAnswer>,
    agents_to_transfer_to: Option<Vec<String>>,
    require_speech_before_tool_call: Option<bool>,
    speech_before_tool_call: Option<CreateToolRequestSpeechBeforeToolCall>,
    respond_after_sec: Option<f64>,
    wait_for_speech_before_tool_call: Option<bool>,
    forbid_speech_after_tool_call: Option<bool>,
    forbid_tool_call_after_speech: Option<bool>,
    allow_tool_chaining: Option<bool>,
    wait_for_response: Option<bool>,
    uninterruptible: Option<bool>,
    can_run_during_user_speech: Option<bool>,
    context: Option<String>,
    project: Option<String>,
}

impl CreateToolRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CreateToolRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn execution_mode(mut self, value: CreateToolRequestExecutionMode) -> Self {
        self.execution_mode = Some(value);
        self
    }

    pub fn parameters(mut self, value: CreateToolRequestParameters) -> Self {
        self.parameters = Some(value);
        self
    }

    pub fn parameter_locations(mut self, value: HashMap<String, CreateToolRequestParameterLocationsValue>) -> Self {
        self.parameter_locations = Some(value);
        self
    }

    pub fn endpoint_method(mut self, value: CreateToolRequestEndpointMethod) -> Self {
        self.endpoint_method = Some(value);
        self
    }

    pub fn endpoint_url(mut self, value: impl Into<String>) -> Self {
        self.endpoint_url = Some(value.into());
        self
    }

    pub fn endpoint_headers(mut self, value: HashMap<String, String>) -> Self {
        self.endpoint_headers = Some(value);
        self
    }

    pub fn endpoint_timeout_ms(mut self, value: i64) -> Self {
        self.endpoint_timeout_ms = Some(value);
        self
    }

    pub fn tool_call_output_timeout_ms(mut self, value: i64) -> Self {
        self.tool_call_output_timeout_ms = Some(value);
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    pub fn sip(mut self, value: TransferSip) -> Self {
        self.sip = Some(value);
        self
    }

    pub fn dtmf(mut self, value: impl Into<String>) -> Self {
        self.dtmf = Some(value.into());
        self
    }

    pub fn post_transfer_message(mut self, value: impl Into<String>) -> Self {
        self.post_transfer_message = Some(value.into());
        self
    }

    pub fn dynamic_dtmf(mut self, value: bool) -> Self {
        self.dynamic_dtmf = Some(value);
        self
    }

    pub fn use_agent_phone_number(mut self, value: bool) -> Self {
        self.use_agent_phone_number = Some(value);
        self
    }

    pub fn detect_voicemail(mut self, value: bool) -> Self {
        self.detect_voicemail = Some(value);
        self
    }

    pub fn keep_listening(mut self, value: bool) -> Self {
        self.keep_listening = Some(value);
        self
    }

    pub fn on_transfer_no_answer(mut self, value: CreateToolRequestOnTransferNoAnswer) -> Self {
        self.on_transfer_no_answer = Some(value);
        self
    }

    pub fn agents_to_transfer_to(mut self, value: Vec<String>) -> Self {
        self.agents_to_transfer_to = Some(value);
        self
    }

    pub fn require_speech_before_tool_call(mut self, value: bool) -> Self {
        self.require_speech_before_tool_call = Some(value);
        self
    }

    pub fn speech_before_tool_call(mut self, value: CreateToolRequestSpeechBeforeToolCall) -> Self {
        self.speech_before_tool_call = Some(value);
        self
    }

    pub fn respond_after_sec(mut self, value: f64) -> Self {
        self.respond_after_sec = Some(value);
        self
    }

    pub fn wait_for_speech_before_tool_call(mut self, value: bool) -> Self {
        self.wait_for_speech_before_tool_call = Some(value);
        self
    }

    pub fn forbid_speech_after_tool_call(mut self, value: bool) -> Self {
        self.forbid_speech_after_tool_call = Some(value);
        self
    }

    pub fn forbid_tool_call_after_speech(mut self, value: bool) -> Self {
        self.forbid_tool_call_after_speech = Some(value);
        self
    }

    pub fn allow_tool_chaining(mut self, value: bool) -> Self {
        self.allow_tool_chaining = Some(value);
        self
    }

    pub fn wait_for_response(mut self, value: bool) -> Self {
        self.wait_for_response = Some(value);
        self
    }

    pub fn uninterruptible(mut self, value: bool) -> Self {
        self.uninterruptible = Some(value);
        self
    }

    pub fn can_run_during_user_speech(mut self, value: bool) -> Self {
        self.can_run_during_user_speech = Some(value);
        self
    }

    pub fn context(mut self, value: impl Into<String>) -> Self {
        self.context = Some(value.into());
        self
    }

    pub fn project(mut self, value: impl Into<String>) -> Self {
        self.project = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateToolRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateToolRequestBuilder::name)
    /// - [`description`](CreateToolRequestBuilder::description)
    /// - [`r#type`](CreateToolRequestBuilder::r#type)
    /// - [`execution_mode`](CreateToolRequestBuilder::execution_mode)
    pub fn build(self) -> Result<CreateToolRequest, BuildError> {
        Ok(CreateToolRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description.ok_or_else(|| BuildError::missing_field("description"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            execution_mode: self.execution_mode.ok_or_else(|| BuildError::missing_field("execution_mode"))?,
            parameters: self.parameters,
            parameter_locations: self.parameter_locations,
            endpoint_method: self.endpoint_method,
            endpoint_url: self.endpoint_url,
            endpoint_headers: self.endpoint_headers,
            endpoint_timeout_ms: self.endpoint_timeout_ms,
            tool_call_output_timeout_ms: self.tool_call_output_timeout_ms,
            phone_number: self.phone_number,
            sip: self.sip,
            dtmf: self.dtmf,
            post_transfer_message: self.post_transfer_message,
            dynamic_dtmf: self.dynamic_dtmf,
            use_agent_phone_number: self.use_agent_phone_number,
            detect_voicemail: self.detect_voicemail,
            keep_listening: self.keep_listening,
            on_transfer_no_answer: self.on_transfer_no_answer,
            agents_to_transfer_to: self.agents_to_transfer_to,
            require_speech_before_tool_call: self.require_speech_before_tool_call,
            speech_before_tool_call: self.speech_before_tool_call,
            respond_after_sec: self.respond_after_sec,
            wait_for_speech_before_tool_call: self.wait_for_speech_before_tool_call,
            forbid_speech_after_tool_call: self.forbid_speech_after_tool_call,
            forbid_tool_call_after_speech: self.forbid_tool_call_after_speech,
            allow_tool_chaining: self.allow_tool_chaining,
            wait_for_response: self.wait_for_response,
            uninterruptible: self.uninterruptible,
            can_run_during_user_speech: self.can_run_during_user_speech,
            context: self.context,
            project: self.project,
        })
    }
}

