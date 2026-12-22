pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateAgentRequest {
    /// Deprecated alias of `slug`; agents have no separate display name. If both `name` and `slug` are provided, `slug` takes precedence and `name` is set to the same value. Can only contain lowercase letters, numbers and hyphens. Must be unique within the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// URL-friendly agent slug, which also serves as the agent's `name`. Can only contain lowercase letters, numbers and hyphens. Must be unique within the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// When set to `null`, the agent will not be associated with a phone number anymore. When set to `"assign-automatically"`, the agent will be assigned a random phone number if it doesn't have one yet. If the agent already has a phone number, `"assign-automatically"` has no effect. When set to `"custom"`, you must provide `custom_phone_numbers`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<UpdateAgentRequestPhoneNumber>,
    /// The custom phone number to use for the agent in E.164 format (e.g., +1234567890). This field is deprecated. Use `custom_phone_numbers` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_phone_number: Option<String>,
    /// Array of custom phone numbers in E.164 format (e.g., ["+1234567890", "+0987654321"]). The agent will be able to receive phone calls on any of these numbers. Required when `phone_number` is set to `"custom"`. All phone numbers must be unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_phone_numbers: Option<Vec<String>>,
    /// The timezone of the agent. Used to format system variables like `{{system_time}}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// The voice ID to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_id: Option<String>,
    /// Additional voice IDs that, together with `voice_id`, form the agent's voice set. Each conversation is assigned one voice from the set, chosen at random with equal probability. Must not include `voice_id` and must not contain duplicates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_voice_ids: Option<Vec<String>>,
    /// The audio format of the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_format: Option<UpdateAgentRequestAudioFormat>,
    /// The audio speed of the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub audio_speed: Option<f64>,
    /// The background noise level of the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub background_noise_level: Option<f64>,
    /// The background noise type. Can be "office", "call-center", "coffee-shop", or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_noise: Option<UpdateAgentRequestBackgroundNoise>,
    /// When `true`, the welcome message will be automatically generated and the `welcome_message` field will be ignored. When omitted and a non-empty `welcome_message` is provided, defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_welcome_message: Option<bool>,
    /// When `false`, the welcome message will not be interruptible by the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_welcome_message_interruptible: Option<bool>,
    /// Number of seconds of inactivity before the conversation WebSocket is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_timeout_sec: Option<i64>,
    /// Play an uninterruptible welcome message on incoming calls, then transcribe the caller without responding. Silence timeout and call duration limits still apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_only_inbound_enabled: Option<bool>,
    /// Welcome message for listen-only incoming calls. Can contain template variables like `{{customer_name}}`. Must be nonempty when `listen_only_inbound_enabled` is `true`. Replaces `welcome_message` for these calls, regardless of `generate_welcome_message`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_only_inbound_message: Option<String>,
    /// Message to play when the conversation starts. Can contain template variables like `{{customer_name}}`. Ignored when `generate_welcome_message` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_message: Option<String>,
    /// Instructions for the conversation. Can contain template variables like `{{subject}}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    /// Template variables saved on the agent, keyed by snake_case variable name, for use in the welcome message and the system prompt. Each value is an object such as `{"default_value": "Sarah"}`, not a plain string. Leave a variable out to require every conversation to provide it. To set values for a single conversation, pass plain strings in that conversation's `template_variables` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_variables: Option<HashMap<String, UpdateAgentRequestTemplateVariablesValue>>,
    /// Array of built-in or custom tool names to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<UpdateAgentRequestToolsItem>>,
    /// Configuration overrides for built-in tools, keyed by built-in tool ID: `tool_natural_conversation_ending`, `tool_keypad_input`, `tool_web_search`, `tool_web_fetch`, or `tool_choose_not_to_respond` (the tool name prefixed with `tool_`; bare tool names such as `natural_conversation_ending` are rejected). Replaces the agent's stored map; built-in tools not listed here use their default configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub built_in_tool_configs: Option<BuiltInToolConfigs>,
    /// Array of task objects with `name` and `description` fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<Task>>,
    /// Whether the agent writes the no-input prompt from the conversation so far instead of repeating `no_input_poke_text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_no_input_poke_text: Option<bool>,
    /// Seconds of silence before the agent prompts the user. `null` disables the prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_input_poke_sec: Option<i64>,
    /// The prompt the agent speaks after `no_input_poke_sec` of silence. Ignored when `generate_no_input_poke_text` is true. Prefer this to sending `say` from your own timer: the agent knows the user went quiet, and the timer waits while the agent is speaking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_input_poke_text: Option<String>,
    /// Seconds of silence before ending the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_input_end_conversation_sec: Option<i64>,
    /// When `true`, the assistant will produce backchannel responses (e.g. "mm-hmm") while the user is speaking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_assistant_backchannel: Option<bool>,
    /// How aggressively the assistant produces backchannel responses. Only relevant when `enable_assistant_backchannel` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub assistant_backchannel_aggressiveness: Option<f64>,
    /// Controls how long transcripts and audio recordings are retained before deletion. Custom deletion windows and zero data retention require the Enterprise plan. On other plans only the default policy, which retains transcripts and audio indefinitely, is accepted; any other policy returns `403` with code `data_retention_not_allowed`. Resubmitting the agent's current policy is allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_retention_policy: Option<DataRetentionPolicy>,
    /// Pool of phone numbers used for outbound calls. Set to `null` to remove the pool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound_number_pool: Option<OutboundNumberPool>,
    /// Array of procedure IDs associated with the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub procedure_ids: Option<Vec<String>>,
    /// Array of third-party integrations enabled for the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<AgentIntegration>>,
    /// ISO 639-1 language code that sets the agent's default language to recognize and speak. Welcome message and no input poke text should be in this language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_language: Option<LanguageCode>,
    /// Array of additional ISO 639-1 language codes that the agent should be able to recognize and speak. Should not include `default_language`. When `multilingual_mode` is `"auto"`, a maximum of 2 additional languages is allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_languages: Option<Vec<LanguageCode>>,
    /// Array of ISO 639-1 language codes that the agent should be able to recognize. This field is deprecated. Use `default_language` and `additional_languages` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<LanguageCode>>,
    /// If `"auto"`, each user audio is automatically identified for the language to respond in. If `"request"`, user must request to change language (recommended). If `"initial"` the first turn user audio determines the language for the rest of the conversation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multilingual_mode: Option<UpdateAgentRequestMultilingualMode>,
    /// Push to talk mode. User must send mute/unmute messages to turn on/off listening to audio. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push_to_talk: Option<bool>,
    /// The intelligence level of the agent. `high` uses a more capable model for more complex reasoning, while `standard` is optimized for lower latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intelligence_level: Option<UpdateAgentRequestIntelligenceLevel>,
    /// The Phonic speech-to-speech model to generate with. `phonic-latest` uses the newest Phonic model and `phonic-1-latest` the newest Phonic 1 model, so an agent on one moves to new models as they ship. Omit it to use the current default model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<UpdateAgentRequestModel>,
    /// The Phonic speech-to-speech model to generate with. This field is deprecated. Use `model` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phonic_model: Option<UpdateAgentRequestPhonicModel>,
    /// These words, or short phrases, will be more accurately recognized by the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boosted_keywords: Option<Vec<String>>,
    /// Array of `{ word, pronunciation }` entries. Words must be unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronunciation_dictionary: Option<Vec<UpdateAgentRequestPronunciationDictionaryItem>>,
    /// Minimum number of words required to interrupt the assistant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_words_to_interrupt: Option<i64>,
    /// How long the agent waits after the user stops speaking before taking its turn. `"eager"` responds fastest; `"very_patient"` waits the longest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_taking: Option<UpdateAgentRequestTurnTaking>,
    /// Maximum duration of a conversation in seconds. When the limit is reached, the conversation is ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_conversation_duration_sec: Option<i64>,
    /// Whether to listen for the beep at the end of a voicemail greeting and tell the agent when it hears one. Runs during the first 45 seconds of outbound phone calls and WebSocket conversations, and never on inbound phone calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detect_voicemail_tone: Option<bool>,
    /// How the user talks to the agent. `"speech"` takes user audio; `"text"` takes typed user turns sent with `generate_reply` and `user_message`. Must match `output_modality`. Agents with `"text"` modality cannot have phone numbers. `"text"` is enabled only by request; contact the Phonic team to turn it on for your organization. For testing an agent with text, you can use [turn replay](/docs/build/agents/replay) (`POST /conversation_items/{id}/replay`) or [`POST /responses`](/api-reference/responses/create).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_modality: Option<UpdateAgentRequestInputModality>,
    /// How the agent replies. `"speech"` streams synthesized audio; `"text"` sends text only. Must match `input_modality`. `"text"` is enabled only by request; see `input_modality`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modality: Option<UpdateAgentRequestOutputModality>,
    /// Milliseconds to wait before playing the welcome message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_message_delay_ms: Option<i64>,
    /// When not `null`, at the beginning of the conversation the agent will make a POST request to this endpoint to get configuration options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration_endpoint: Option<UpdateAgentRequestConfigurationEndpoint>,
    /// Float between 0.0 and 1.0 representing the percentage of inbound calls handled by Agent. Requires `phone_number` to be set when less than 1.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub inbound_rollout: Option<f64>,
    /// E.164 formatted phone number where non-agent calls will be forwarded. Required when `inbound_rollout < 1.0`, must be `null` when `inbound_rollout = 1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_rollout_forward_phone_number: Option<String>,
    /// Voice activity detection prebuffer duration in milliseconds. Deprecated. Stored on the agent but ignored at runtime. Use `turn_taking`, or send VAD settings in the conversation config instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vad_prebuffer_duration_ms: Option<i64>,
    /// Minimum speech duration for voice activity detection in milliseconds. Deprecated. Stored on the agent but ignored at runtime. Use `turn_taking`, or send VAD settings in the conversation config instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vad_min_speech_duration_ms: Option<i64>,
    /// Minimum silence duration for voice activity detection in milliseconds. Deprecated. Stored on the agent but ignored at runtime. Use `turn_taking`, or send VAD settings in the conversation config instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vad_min_silence_duration_ms: Option<i64>,
    /// Voice activity detection threshold. Deprecated. Stored on the agent but ignored at runtime. Use `turn_taking`, or send VAD settings in the conversation config instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vad_threshold: Option<f64>,
    /// When `true`, PII and PHI are redacted from text transcripts (e.g. replaced with tags like `[PHONE]`) and bleeped from audio recordings after the conversation ends. Requires the Enterprise plan; turning it on for an agent on other plans returns `403` with code `redaction_not_allowed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_redaction: Option<bool>,
    /// The types of PII and PHI to redact when `enable_redaction` is `true`. `null` redacts all PII and PHI. Must contain at least one item when not `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redaction_entities: Option<Vec<UpdateAgentRequestRedactionEntitiesItem>>,
    /// When `true`, an inaudible watermark is embedded in the audio the agent generates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_watermarking: Option<bool>,
    /// Array of MCP server IDs to make available to the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_server_ids: Option<Vec<String>>,
    /// Names of observability integrations to enable for the agent. Each must be one of the supported providers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_integrations: Option<Vec<String>>,
    /// Name of an external storage policy in the same project that conversation artifacts are delivered to. Set to `null` to stop delivering artifacts. Requires zero data retention.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_storage_policy: Option<String>,
    /// The name of the project containing the agent. Only used when `nameOrId` is a name.
    #[serde(skip)]
    pub project: Option<String>,
}

impl UpdateAgentRequest {
    pub fn builder() -> UpdateAgentRequestBuilder {
        <UpdateAgentRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAgentRequestBuilder {
    name: Option<String>,
    slug: Option<String>,
    phone_number: Option<UpdateAgentRequestPhoneNumber>,
    custom_phone_number: Option<String>,
    custom_phone_numbers: Option<Vec<String>>,
    timezone: Option<String>,
    voice_id: Option<String>,
    additional_voice_ids: Option<Vec<String>>,
    audio_format: Option<UpdateAgentRequestAudioFormat>,
    audio_speed: Option<f64>,
    background_noise_level: Option<f64>,
    background_noise: Option<UpdateAgentRequestBackgroundNoise>,
    generate_welcome_message: Option<bool>,
    is_welcome_message_interruptible: Option<bool>,
    websocket_timeout_sec: Option<i64>,
    listen_only_inbound_enabled: Option<bool>,
    listen_only_inbound_message: Option<String>,
    welcome_message: Option<String>,
    system_prompt: Option<String>,
    template_variables: Option<HashMap<String, UpdateAgentRequestTemplateVariablesValue>>,
    tools: Option<Vec<UpdateAgentRequestToolsItem>>,
    built_in_tool_configs: Option<BuiltInToolConfigs>,
    tasks: Option<Vec<Task>>,
    generate_no_input_poke_text: Option<bool>,
    no_input_poke_sec: Option<i64>,
    no_input_poke_text: Option<String>,
    no_input_end_conversation_sec: Option<i64>,
    enable_assistant_backchannel: Option<bool>,
    assistant_backchannel_aggressiveness: Option<f64>,
    data_retention_policy: Option<DataRetentionPolicy>,
    outbound_number_pool: Option<OutboundNumberPool>,
    procedure_ids: Option<Vec<String>>,
    integrations: Option<Vec<AgentIntegration>>,
    default_language: Option<LanguageCode>,
    additional_languages: Option<Vec<LanguageCode>>,
    languages: Option<Vec<LanguageCode>>,
    multilingual_mode: Option<UpdateAgentRequestMultilingualMode>,
    push_to_talk: Option<bool>,
    intelligence_level: Option<UpdateAgentRequestIntelligenceLevel>,
    model: Option<UpdateAgentRequestModel>,
    phonic_model: Option<UpdateAgentRequestPhonicModel>,
    boosted_keywords: Option<Vec<String>>,
    pronunciation_dictionary: Option<Vec<UpdateAgentRequestPronunciationDictionaryItem>>,
    min_words_to_interrupt: Option<i64>,
    turn_taking: Option<UpdateAgentRequestTurnTaking>,
    max_conversation_duration_sec: Option<i64>,
    detect_voicemail_tone: Option<bool>,
    input_modality: Option<UpdateAgentRequestInputModality>,
    output_modality: Option<UpdateAgentRequestOutputModality>,
    welcome_message_delay_ms: Option<i64>,
    configuration_endpoint: Option<UpdateAgentRequestConfigurationEndpoint>,
    inbound_rollout: Option<f64>,
    inbound_rollout_forward_phone_number: Option<String>,
    vad_prebuffer_duration_ms: Option<i64>,
    vad_min_speech_duration_ms: Option<i64>,
    vad_min_silence_duration_ms: Option<i64>,
    vad_threshold: Option<f64>,
    enable_redaction: Option<bool>,
    redaction_entities: Option<Vec<UpdateAgentRequestRedactionEntitiesItem>>,
    enable_watermarking: Option<bool>,
    mcp_server_ids: Option<Vec<String>>,
    observability_integrations: Option<Vec<String>>,
    external_storage_policy: Option<String>,
    project: Option<String>,
}

impl UpdateAgentRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }

    pub fn phone_number(mut self, value: UpdateAgentRequestPhoneNumber) -> Self {
        self.phone_number = Some(value);
        self
    }

    pub fn custom_phone_number(mut self, value: impl Into<String>) -> Self {
        self.custom_phone_number = Some(value.into());
        self
    }

    pub fn custom_phone_numbers(mut self, value: Vec<String>) -> Self {
        self.custom_phone_numbers = Some(value);
        self
    }

    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    pub fn voice_id(mut self, value: impl Into<String>) -> Self {
        self.voice_id = Some(value.into());
        self
    }

    pub fn additional_voice_ids(mut self, value: Vec<String>) -> Self {
        self.additional_voice_ids = Some(value);
        self
    }

    pub fn audio_format(mut self, value: UpdateAgentRequestAudioFormat) -> Self {
        self.audio_format = Some(value);
        self
    }

    pub fn audio_speed(mut self, value: f64) -> Self {
        self.audio_speed = Some(value);
        self
    }

    pub fn background_noise_level(mut self, value: f64) -> Self {
        self.background_noise_level = Some(value);
        self
    }

    pub fn background_noise(mut self, value: UpdateAgentRequestBackgroundNoise) -> Self {
        self.background_noise = Some(value);
        self
    }

    pub fn generate_welcome_message(mut self, value: bool) -> Self {
        self.generate_welcome_message = Some(value);
        self
    }

    pub fn is_welcome_message_interruptible(mut self, value: bool) -> Self {
        self.is_welcome_message_interruptible = Some(value);
        self
    }

    pub fn websocket_timeout_sec(mut self, value: i64) -> Self {
        self.websocket_timeout_sec = Some(value);
        self
    }

    pub fn listen_only_inbound_enabled(mut self, value: bool) -> Self {
        self.listen_only_inbound_enabled = Some(value);
        self
    }

    pub fn listen_only_inbound_message(mut self, value: impl Into<String>) -> Self {
        self.listen_only_inbound_message = Some(value.into());
        self
    }

    pub fn welcome_message(mut self, value: impl Into<String>) -> Self {
        self.welcome_message = Some(value.into());
        self
    }

    pub fn system_prompt(mut self, value: impl Into<String>) -> Self {
        self.system_prompt = Some(value.into());
        self
    }

    pub fn template_variables(mut self, value: HashMap<String, UpdateAgentRequestTemplateVariablesValue>) -> Self {
        self.template_variables = Some(value);
        self
    }

    pub fn tools(mut self, value: Vec<UpdateAgentRequestToolsItem>) -> Self {
        self.tools = Some(value);
        self
    }

    pub fn built_in_tool_configs(mut self, value: BuiltInToolConfigs) -> Self {
        self.built_in_tool_configs = Some(value);
        self
    }

    pub fn tasks(mut self, value: Vec<Task>) -> Self {
        self.tasks = Some(value);
        self
    }

    pub fn generate_no_input_poke_text(mut self, value: bool) -> Self {
        self.generate_no_input_poke_text = Some(value);
        self
    }

    pub fn no_input_poke_sec(mut self, value: i64) -> Self {
        self.no_input_poke_sec = Some(value);
        self
    }

    pub fn no_input_poke_text(mut self, value: impl Into<String>) -> Self {
        self.no_input_poke_text = Some(value.into());
        self
    }

    pub fn no_input_end_conversation_sec(mut self, value: i64) -> Self {
        self.no_input_end_conversation_sec = Some(value);
        self
    }

    pub fn enable_assistant_backchannel(mut self, value: bool) -> Self {
        self.enable_assistant_backchannel = Some(value);
        self
    }

    pub fn assistant_backchannel_aggressiveness(mut self, value: f64) -> Self {
        self.assistant_backchannel_aggressiveness = Some(value);
        self
    }

    pub fn data_retention_policy(mut self, value: DataRetentionPolicy) -> Self {
        self.data_retention_policy = Some(value);
        self
    }

    pub fn outbound_number_pool(mut self, value: OutboundNumberPool) -> Self {
        self.outbound_number_pool = Some(value);
        self
    }

    pub fn procedure_ids(mut self, value: Vec<String>) -> Self {
        self.procedure_ids = Some(value);
        self
    }

    pub fn integrations(mut self, value: Vec<AgentIntegration>) -> Self {
        self.integrations = Some(value);
        self
    }

    pub fn default_language(mut self, value: LanguageCode) -> Self {
        self.default_language = Some(value);
        self
    }

    pub fn additional_languages(mut self, value: Vec<LanguageCode>) -> Self {
        self.additional_languages = Some(value);
        self
    }

    pub fn languages(mut self, value: Vec<LanguageCode>) -> Self {
        self.languages = Some(value);
        self
    }

    pub fn multilingual_mode(mut self, value: UpdateAgentRequestMultilingualMode) -> Self {
        self.multilingual_mode = Some(value);
        self
    }

    pub fn push_to_talk(mut self, value: bool) -> Self {
        self.push_to_talk = Some(value);
        self
    }

    pub fn intelligence_level(mut self, value: UpdateAgentRequestIntelligenceLevel) -> Self {
        self.intelligence_level = Some(value);
        self
    }

    pub fn model(mut self, value: UpdateAgentRequestModel) -> Self {
        self.model = Some(value);
        self
    }

    pub fn phonic_model(mut self, value: UpdateAgentRequestPhonicModel) -> Self {
        self.phonic_model = Some(value);
        self
    }

    pub fn boosted_keywords(mut self, value: Vec<String>) -> Self {
        self.boosted_keywords = Some(value);
        self
    }

    pub fn pronunciation_dictionary(mut self, value: Vec<UpdateAgentRequestPronunciationDictionaryItem>) -> Self {
        self.pronunciation_dictionary = Some(value);
        self
    }

    pub fn min_words_to_interrupt(mut self, value: i64) -> Self {
        self.min_words_to_interrupt = Some(value);
        self
    }

    pub fn turn_taking(mut self, value: UpdateAgentRequestTurnTaking) -> Self {
        self.turn_taking = Some(value);
        self
    }

    pub fn max_conversation_duration_sec(mut self, value: i64) -> Self {
        self.max_conversation_duration_sec = Some(value);
        self
    }

    pub fn detect_voicemail_tone(mut self, value: bool) -> Self {
        self.detect_voicemail_tone = Some(value);
        self
    }

    pub fn input_modality(mut self, value: UpdateAgentRequestInputModality) -> Self {
        self.input_modality = Some(value);
        self
    }

    pub fn output_modality(mut self, value: UpdateAgentRequestOutputModality) -> Self {
        self.output_modality = Some(value);
        self
    }

    pub fn welcome_message_delay_ms(mut self, value: i64) -> Self {
        self.welcome_message_delay_ms = Some(value);
        self
    }

    pub fn configuration_endpoint(mut self, value: UpdateAgentRequestConfigurationEndpoint) -> Self {
        self.configuration_endpoint = Some(value);
        self
    }

    pub fn inbound_rollout(mut self, value: f64) -> Self {
        self.inbound_rollout = Some(value);
        self
    }

    pub fn inbound_rollout_forward_phone_number(mut self, value: impl Into<String>) -> Self {
        self.inbound_rollout_forward_phone_number = Some(value.into());
        self
    }

    pub fn vad_prebuffer_duration_ms(mut self, value: i64) -> Self {
        self.vad_prebuffer_duration_ms = Some(value);
        self
    }

    pub fn vad_min_speech_duration_ms(mut self, value: i64) -> Self {
        self.vad_min_speech_duration_ms = Some(value);
        self
    }

    pub fn vad_min_silence_duration_ms(mut self, value: i64) -> Self {
        self.vad_min_silence_duration_ms = Some(value);
        self
    }

    pub fn vad_threshold(mut self, value: f64) -> Self {
        self.vad_threshold = Some(value);
        self
    }

    pub fn enable_redaction(mut self, value: bool) -> Self {
        self.enable_redaction = Some(value);
        self
    }

    pub fn redaction_entities(mut self, value: Vec<UpdateAgentRequestRedactionEntitiesItem>) -> Self {
        self.redaction_entities = Some(value);
        self
    }

    pub fn enable_watermarking(mut self, value: bool) -> Self {
        self.enable_watermarking = Some(value);
        self
    }

    pub fn mcp_server_ids(mut self, value: Vec<String>) -> Self {
        self.mcp_server_ids = Some(value);
        self
    }

    pub fn observability_integrations(mut self, value: Vec<String>) -> Self {
        self.observability_integrations = Some(value);
        self
    }

    pub fn external_storage_policy(mut self, value: impl Into<String>) -> Self {
        self.external_storage_policy = Some(value.into());
        self
    }

    pub fn project(mut self, value: impl Into<String>) -> Self {
        self.project = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateAgentRequest`].
    pub fn build(self) -> Result<UpdateAgentRequest, BuildError> {
        Ok(UpdateAgentRequest {
            name: self.name,
            slug: self.slug,
            phone_number: self.phone_number,
            custom_phone_number: self.custom_phone_number,
            custom_phone_numbers: self.custom_phone_numbers,
            timezone: self.timezone,
            voice_id: self.voice_id,
            additional_voice_ids: self.additional_voice_ids,
            audio_format: self.audio_format,
            audio_speed: self.audio_speed,
            background_noise_level: self.background_noise_level,
            background_noise: self.background_noise,
            generate_welcome_message: self.generate_welcome_message,
            is_welcome_message_interruptible: self.is_welcome_message_interruptible,
            websocket_timeout_sec: self.websocket_timeout_sec,
            listen_only_inbound_enabled: self.listen_only_inbound_enabled,
            listen_only_inbound_message: self.listen_only_inbound_message,
            welcome_message: self.welcome_message,
            system_prompt: self.system_prompt,
            template_variables: self.template_variables,
            tools: self.tools,
            built_in_tool_configs: self.built_in_tool_configs,
            tasks: self.tasks,
            generate_no_input_poke_text: self.generate_no_input_poke_text,
            no_input_poke_sec: self.no_input_poke_sec,
            no_input_poke_text: self.no_input_poke_text,
            no_input_end_conversation_sec: self.no_input_end_conversation_sec,
            enable_assistant_backchannel: self.enable_assistant_backchannel,
            assistant_backchannel_aggressiveness: self.assistant_backchannel_aggressiveness,
            data_retention_policy: self.data_retention_policy,
            outbound_number_pool: self.outbound_number_pool,
            procedure_ids: self.procedure_ids,
            integrations: self.integrations,
            default_language: self.default_language,
            additional_languages: self.additional_languages,
            languages: self.languages,
            multilingual_mode: self.multilingual_mode,
            push_to_talk: self.push_to_talk,
            intelligence_level: self.intelligence_level,
            model: self.model,
            phonic_model: self.phonic_model,
            boosted_keywords: self.boosted_keywords,
            pronunciation_dictionary: self.pronunciation_dictionary,
            min_words_to_interrupt: self.min_words_to_interrupt,
            turn_taking: self.turn_taking,
            max_conversation_duration_sec: self.max_conversation_duration_sec,
            detect_voicemail_tone: self.detect_voicemail_tone,
            input_modality: self.input_modality,
            output_modality: self.output_modality,
            welcome_message_delay_ms: self.welcome_message_delay_ms,
            configuration_endpoint: self.configuration_endpoint,
            inbound_rollout: self.inbound_rollout,
            inbound_rollout_forward_phone_number: self.inbound_rollout_forward_phone_number,
            vad_prebuffer_duration_ms: self.vad_prebuffer_duration_ms,
            vad_min_speech_duration_ms: self.vad_min_speech_duration_ms,
            vad_min_silence_duration_ms: self.vad_min_silence_duration_ms,
            vad_threshold: self.vad_threshold,
            enable_redaction: self.enable_redaction,
            redaction_entities: self.redaction_entities,
            enable_watermarking: self.enable_watermarking,
            mcp_server_ids: self.mcp_server_ids,
            observability_integrations: self.observability_integrations,
            external_storage_policy: self.external_storage_policy,
            project: self.project,
        })
    }
}

