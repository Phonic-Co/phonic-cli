pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Agent {
    /// The ID of the agent.
    #[serde(default)]
    pub id: String,
    /// The name of the agent. Always equal to `slug`; agents have no separate display name.
    #[serde(default)]
    pub name: String,
    /// The phone number that the agent uses to accept calls. `null` if the agent is not associated with a phone number, in which can the agent can be used via WebSockets. This field is deprecated. Use `phone_numbers` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Array of phone numbers that the agent uses to accept phone calls.
    #[serde(default)]
    pub phone_numbers: Vec<String>,
    /// The project the agent belongs to.
    #[serde(default)]
    pub project: AgentProject,
    /// The timezone of the agent. Used to format system variables like `{{system_time}}`.
    #[serde(default)]
    pub timezone: String,
    /// The voice ID of the agent.
    #[serde(default)]
    pub voice_id: String,
    /// Additional voice IDs that, together with `voice_id`, form the agent's voice set. Each conversation is assigned one voice from the set, chosen at random with equal probability.
    #[serde(default)]
    pub additional_voice_ids: Vec<String>,
    /// The audio format of the agent. If the agent has a phone number, the audio format will be `mulaw_8000`.
    pub audio_format: AgentAudioFormat,
    /// The audio speed of the agent. Must be a multiple of 0.1.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub audio_speed: f64,
    /// The background noise level of the agent. Must be between 0 and 1.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub background_noise_level: f64,
    /// The background noise type. Can be "office", "call-center", "coffee-shop", or null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_noise: Option<AgentBackgroundNoise>,
    /// When `true`, the welcome message will be automatically generated and the `welcome_message` field will be ignored.
    #[serde(default)]
    pub generate_welcome_message: bool,
    /// When `false`, the welcome message will not be interruptible by the user.
    #[serde(default)]
    pub is_welcome_message_interruptible: bool,
    /// Number of seconds of inactivity before the conversation WebSocket is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_timeout_sec: Option<i64>,
    /// Play an uninterruptible welcome message on incoming calls, then transcribe the caller without responding. Silence timeout and call duration limits still apply.
    #[serde(default)]
    pub listen_only_inbound_enabled: bool,
    /// Welcome message for listen-only incoming calls. Can contain template variables like `{{customer_name}}`. Must be nonempty when `listen_only_inbound_enabled` is `true`. Replaces `welcome_message` for these calls, regardless of `generate_welcome_message`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_only_inbound_message: Option<String>,
    /// Message to play when the conversation starts. Ignored when `generate_welcome_message` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub welcome_message: Option<String>,
    /// Instructions for the conversation.
    #[serde(default)]
    pub system_prompt: String,
    /// Template variables that the agent can use in the welcome message and the system prompt.
    #[serde(default)]
    pub template_variables: HashMap<String, AgentTemplateVariablesValue>,
    /// List of tools available to the agent.
    #[serde(default)]
    pub tools: Vec<AgentToolsItem>,
    /// Configuration overrides for built-in tools, keyed by built-in tool ID: `tool_natural_conversation_ending`, `tool_keypad_input`, `tool_web_search`, `tool_web_fetch`, or `tool_choose_not_to_respond` (the tool name prefixed with `tool_`; bare tool names such as `natural_conversation_ending` are rejected).
    #[serde(default)]
    pub built_in_tool_configs: BuiltInToolConfigs,
    /// Tasks for the agent to complete during the conversation.
    #[serde(default)]
    pub tasks: Vec<Task>,
    /// Whether the agent writes the no-input prompt from the conversation so far instead of repeating `no_input_poke_text`.
    #[serde(default)]
    pub generate_no_input_poke_text: bool,
    /// Seconds of silence before the agent prompts the user. `null` disables the prompt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_input_poke_sec: Option<i64>,
    /// The prompt the agent speaks after `no_input_poke_sec` of silence. Ignored when `generate_no_input_poke_text` is true. Prefer this to sending `say` from your own timer: the agent knows the user went quiet, and the timer waits while the agent is speaking.
    #[serde(default)]
    pub no_input_poke_text: String,
    /// Seconds of silence before ending the conversation.
    #[serde(default)]
    pub no_input_end_conversation_sec: i64,
    /// ISO 639-1 language code that sets the agent's default language to recognize and speak. Welcome message and no input poke text should be in this language.
    pub default_language: LanguageCode,
    /// Array of additional ISO 639-1 language codes that the agent should be able to recognize and speak. Should not include `default_language`. When `multilingual_mode` is `"auto"`, a maximum of 2 additional languages is allowed.
    #[serde(default)]
    pub additional_languages: Vec<LanguageCode>,
    /// Array of ISO 639-1 language codes that the agent should be able to recognize. This field is deprecated. Use `default_language` and `additional_languages` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<LanguageCode>>,
    /// If `"auto"`, each user audio is automatically identified for the language to respond in. If `"request"`, user must request to change language (recommended). If `"initial"` the first turn user audio determines the language for the rest of the conversation.
    pub multilingual_mode: AgentMultilingualMode,
    /// Push to talk mode. User must send mute/unmute messages to turn on/off listening to audio. Defaults to false.
    #[serde(default)]
    pub push_to_talk: bool,
    /// The intelligence level of the agent. `high` uses a more capable model for more complex reasoning, while `standard` is optimized for lower latency.
    pub intelligence_level: AgentIntelligenceLevel,
    /// The Phonic speech-to-speech model to generate with. `phonic-latest` uses the newest Phonic model and `phonic-1-latest` the newest Phonic 1 model, so an agent on one moves to new models as they ship. Omit it to use the current default model.
    pub model: AgentModel,
    /// The Phonic speech-to-speech model to generate with. This field is deprecated. Use `model` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phonic_model: Option<AgentPhonicModel>,
    /// These words, or short phrases, will be more accurately recognized by the agent.
    #[serde(default)]
    pub boosted_keywords: Vec<String>,
    /// IDs of the MCP servers whose tools are available to the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_server_ids: Option<Vec<String>>,
    /// Names of observability integrations enabled for the agent. Each must be one of the supported providers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observability_integrations: Option<Vec<String>>,
    /// Name of the external storage policy that conversation artifacts are delivered to. `null` when the agent doesn't deliver artifacts to external storage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_storage_policy: Option<String>,
    /// Array of `{ word, pronunciation }` entries. Words must be unique.
    #[serde(default)]
    pub pronunciation_dictionary: Vec<AgentPronunciationDictionaryItem>,
    /// Minimum number of words required to interrupt the assistant.
    #[serde(default)]
    pub min_words_to_interrupt: i64,
    /// How long the agent waits after the user stops speaking before taking its turn. `"eager"` responds fastest; `"very_patient"` waits the longest.
    pub turn_taking: AgentTurnTaking,
    /// Maximum duration of a conversation in seconds. When the limit is reached, the conversation is ended.
    #[serde(default)]
    pub max_conversation_duration_sec: i64,
    /// Whether to listen for the beep at the end of a voicemail greeting and tell the agent when it hears one. Runs during the first 45 seconds of outbound phone calls and WebSocket conversations, and never on inbound phone calls.
    #[serde(default)]
    pub detect_voicemail_tone: bool,
    /// How the user talks to the agent. `"speech"` takes user audio; `"text"` takes typed user turns sent with `generate_reply` and `user_message`. Must match `output_modality`. Agents with `"text"` modality cannot have phone numbers. `"text"` is enabled only by request; contact the Phonic team to turn it on for your organization. For testing an agent with text, you can use [turn replay](/docs/build/agents/replay) (`POST /conversation_items/{id}/replay`) or [`POST /responses`](/api-reference/responses/create).
    pub input_modality: AgentInputModality,
    /// How the agent replies. `"speech"` streams synthesized audio; `"text"` sends text only. Must match `input_modality`. `"text"` is enabled only by request; see `input_modality`.
    pub output_modality: AgentOutputModality,
    /// Milliseconds to wait before playing the welcome message.
    #[serde(default)]
    pub welcome_message_delay_ms: i64,
    /// When not `null`, the agent will call this endpoint to get configuration options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration_endpoint: Option<AgentConfigurationEndpoint>,
    /// Float between 0.0 and 1.0 representing the percentage of inbound calls handled by Agent. Requires `phone_number` to be set when less than 1.0.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub inbound_rollout: Option<f64>,
    /// E.164 formatted phone number where non-agent calls will be forwarded. Required when `inbound_rollout < 1.0`, must be `null` when `inbound_rollout = 1.0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbound_rollout_forward_phone_number: Option<String>,
    /// When `true`, PII and PHI are redacted from text transcripts (e.g. replaced with tags like `[PHONE]`) and bleeped from audio recordings after the conversation ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_redaction: Option<bool>,
    /// The types of PII and PHI to redact when `enable_redaction` is `true`. `null` redacts all PII and PHI. Must contain at least one item when not `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redaction_entities: Option<Vec<AgentRedactionEntitiesItem>>,
    /// When `true`, an inaudible watermark is embedded in the audio the agent generates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_watermarking: Option<bool>,
    /// The URL-friendly slug of the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// When `true`, the assistant emits backchannel cues (e.g. "mm-hmm") while the user is speaking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_assistant_backchannel: Option<bool>,
    /// How aggressively the assistant backchannels, from 0 to 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub assistant_backchannel_aggressiveness: Option<f64>,
    /// Third-party integrations enabled for the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrations: Option<Vec<AgentIntegration>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_retention_policy: Option<DataRetentionPolicy>,
    /// When `true`, the agent is disabled. A disabled agent cannot start conversations or be updated, except to release its phone numbers.
    #[serde(default)]
    pub is_disabled: bool,
}

impl Agent {
    pub fn builder() -> AgentBuilder {
        <AgentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentBuilder {
    id: Option<String>,
    name: Option<String>,
    phone_number: Option<String>,
    phone_numbers: Option<Vec<String>>,
    project: Option<AgentProject>,
    timezone: Option<String>,
    voice_id: Option<String>,
    additional_voice_ids: Option<Vec<String>>,
    audio_format: Option<AgentAudioFormat>,
    audio_speed: Option<f64>,
    background_noise_level: Option<f64>,
    background_noise: Option<AgentBackgroundNoise>,
    generate_welcome_message: Option<bool>,
    is_welcome_message_interruptible: Option<bool>,
    websocket_timeout_sec: Option<i64>,
    listen_only_inbound_enabled: Option<bool>,
    listen_only_inbound_message: Option<String>,
    welcome_message: Option<String>,
    system_prompt: Option<String>,
    template_variables: Option<HashMap<String, AgentTemplateVariablesValue>>,
    tools: Option<Vec<AgentToolsItem>>,
    built_in_tool_configs: Option<BuiltInToolConfigs>,
    tasks: Option<Vec<Task>>,
    generate_no_input_poke_text: Option<bool>,
    no_input_poke_sec: Option<i64>,
    no_input_poke_text: Option<String>,
    no_input_end_conversation_sec: Option<i64>,
    default_language: Option<LanguageCode>,
    additional_languages: Option<Vec<LanguageCode>>,
    languages: Option<Vec<LanguageCode>>,
    multilingual_mode: Option<AgentMultilingualMode>,
    push_to_talk: Option<bool>,
    intelligence_level: Option<AgentIntelligenceLevel>,
    model: Option<AgentModel>,
    phonic_model: Option<AgentPhonicModel>,
    boosted_keywords: Option<Vec<String>>,
    mcp_server_ids: Option<Vec<String>>,
    observability_integrations: Option<Vec<String>>,
    external_storage_policy: Option<String>,
    pronunciation_dictionary: Option<Vec<AgentPronunciationDictionaryItem>>,
    min_words_to_interrupt: Option<i64>,
    turn_taking: Option<AgentTurnTaking>,
    max_conversation_duration_sec: Option<i64>,
    detect_voicemail_tone: Option<bool>,
    input_modality: Option<AgentInputModality>,
    output_modality: Option<AgentOutputModality>,
    welcome_message_delay_ms: Option<i64>,
    configuration_endpoint: Option<AgentConfigurationEndpoint>,
    inbound_rollout: Option<f64>,
    inbound_rollout_forward_phone_number: Option<String>,
    enable_redaction: Option<bool>,
    redaction_entities: Option<Vec<AgentRedactionEntitiesItem>>,
    enable_watermarking: Option<bool>,
    slug: Option<String>,
    enable_assistant_backchannel: Option<bool>,
    assistant_backchannel_aggressiveness: Option<f64>,
    integrations: Option<Vec<AgentIntegration>>,
    data_retention_policy: Option<DataRetentionPolicy>,
    is_disabled: Option<bool>,
}

impl AgentBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    pub fn phone_numbers(mut self, value: Vec<String>) -> Self {
        self.phone_numbers = Some(value);
        self
    }

    pub fn project(mut self, value: AgentProject) -> Self {
        self.project = Some(value);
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

    pub fn audio_format(mut self, value: AgentAudioFormat) -> Self {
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

    pub fn background_noise(mut self, value: AgentBackgroundNoise) -> Self {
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

    pub fn template_variables(mut self, value: HashMap<String, AgentTemplateVariablesValue>) -> Self {
        self.template_variables = Some(value);
        self
    }

    pub fn tools(mut self, value: Vec<AgentToolsItem>) -> Self {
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

    pub fn multilingual_mode(mut self, value: AgentMultilingualMode) -> Self {
        self.multilingual_mode = Some(value);
        self
    }

    pub fn push_to_talk(mut self, value: bool) -> Self {
        self.push_to_talk = Some(value);
        self
    }

    pub fn intelligence_level(mut self, value: AgentIntelligenceLevel) -> Self {
        self.intelligence_level = Some(value);
        self
    }

    pub fn model(mut self, value: AgentModel) -> Self {
        self.model = Some(value);
        self
    }

    pub fn phonic_model(mut self, value: AgentPhonicModel) -> Self {
        self.phonic_model = Some(value);
        self
    }

    pub fn boosted_keywords(mut self, value: Vec<String>) -> Self {
        self.boosted_keywords = Some(value);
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

    pub fn pronunciation_dictionary(mut self, value: Vec<AgentPronunciationDictionaryItem>) -> Self {
        self.pronunciation_dictionary = Some(value);
        self
    }

    pub fn min_words_to_interrupt(mut self, value: i64) -> Self {
        self.min_words_to_interrupt = Some(value);
        self
    }

    pub fn turn_taking(mut self, value: AgentTurnTaking) -> Self {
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

    pub fn input_modality(mut self, value: AgentInputModality) -> Self {
        self.input_modality = Some(value);
        self
    }

    pub fn output_modality(mut self, value: AgentOutputModality) -> Self {
        self.output_modality = Some(value);
        self
    }

    pub fn welcome_message_delay_ms(mut self, value: i64) -> Self {
        self.welcome_message_delay_ms = Some(value);
        self
    }

    pub fn configuration_endpoint(mut self, value: AgentConfigurationEndpoint) -> Self {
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

    pub fn enable_redaction(mut self, value: bool) -> Self {
        self.enable_redaction = Some(value);
        self
    }

    pub fn redaction_entities(mut self, value: Vec<AgentRedactionEntitiesItem>) -> Self {
        self.redaction_entities = Some(value);
        self
    }

    pub fn enable_watermarking(mut self, value: bool) -> Self {
        self.enable_watermarking = Some(value);
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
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

    pub fn integrations(mut self, value: Vec<AgentIntegration>) -> Self {
        self.integrations = Some(value);
        self
    }

    pub fn data_retention_policy(mut self, value: DataRetentionPolicy) -> Self {
        self.data_retention_policy = Some(value);
        self
    }

    pub fn is_disabled(mut self, value: bool) -> Self {
        self.is_disabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Agent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgentBuilder::id)
    /// - [`name`](AgentBuilder::name)
    /// - [`phone_numbers`](AgentBuilder::phone_numbers)
    /// - [`project`](AgentBuilder::project)
    /// - [`timezone`](AgentBuilder::timezone)
    /// - [`voice_id`](AgentBuilder::voice_id)
    /// - [`additional_voice_ids`](AgentBuilder::additional_voice_ids)
    /// - [`audio_format`](AgentBuilder::audio_format)
    /// - [`audio_speed`](AgentBuilder::audio_speed)
    /// - [`background_noise_level`](AgentBuilder::background_noise_level)
    /// - [`generate_welcome_message`](AgentBuilder::generate_welcome_message)
    /// - [`is_welcome_message_interruptible`](AgentBuilder::is_welcome_message_interruptible)
    /// - [`listen_only_inbound_enabled`](AgentBuilder::listen_only_inbound_enabled)
    /// - [`system_prompt`](AgentBuilder::system_prompt)
    /// - [`template_variables`](AgentBuilder::template_variables)
    /// - [`tools`](AgentBuilder::tools)
    /// - [`built_in_tool_configs`](AgentBuilder::built_in_tool_configs)
    /// - [`tasks`](AgentBuilder::tasks)
    /// - [`generate_no_input_poke_text`](AgentBuilder::generate_no_input_poke_text)
    /// - [`no_input_poke_text`](AgentBuilder::no_input_poke_text)
    /// - [`no_input_end_conversation_sec`](AgentBuilder::no_input_end_conversation_sec)
    /// - [`default_language`](AgentBuilder::default_language)
    /// - [`additional_languages`](AgentBuilder::additional_languages)
    /// - [`multilingual_mode`](AgentBuilder::multilingual_mode)
    /// - [`push_to_talk`](AgentBuilder::push_to_talk)
    /// - [`intelligence_level`](AgentBuilder::intelligence_level)
    /// - [`model`](AgentBuilder::model)
    /// - [`boosted_keywords`](AgentBuilder::boosted_keywords)
    /// - [`pronunciation_dictionary`](AgentBuilder::pronunciation_dictionary)
    /// - [`min_words_to_interrupt`](AgentBuilder::min_words_to_interrupt)
    /// - [`turn_taking`](AgentBuilder::turn_taking)
    /// - [`max_conversation_duration_sec`](AgentBuilder::max_conversation_duration_sec)
    /// - [`detect_voicemail_tone`](AgentBuilder::detect_voicemail_tone)
    /// - [`input_modality`](AgentBuilder::input_modality)
    /// - [`output_modality`](AgentBuilder::output_modality)
    /// - [`welcome_message_delay_ms`](AgentBuilder::welcome_message_delay_ms)
    /// - [`is_disabled`](AgentBuilder::is_disabled)
    pub fn build(self) -> Result<Agent, BuildError> {
        Ok(Agent {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            phone_number: self.phone_number,
            phone_numbers: self.phone_numbers.ok_or_else(|| BuildError::missing_field("phone_numbers"))?,
            project: self.project.ok_or_else(|| BuildError::missing_field("project"))?,
            timezone: self.timezone.ok_or_else(|| BuildError::missing_field("timezone"))?,
            voice_id: self.voice_id.ok_or_else(|| BuildError::missing_field("voice_id"))?,
            additional_voice_ids: self.additional_voice_ids.ok_or_else(|| BuildError::missing_field("additional_voice_ids"))?,
            audio_format: self.audio_format.ok_or_else(|| BuildError::missing_field("audio_format"))?,
            audio_speed: self.audio_speed.ok_or_else(|| BuildError::missing_field("audio_speed"))?,
            background_noise_level: self.background_noise_level.ok_or_else(|| BuildError::missing_field("background_noise_level"))?,
            background_noise: self.background_noise,
            generate_welcome_message: self.generate_welcome_message.ok_or_else(|| BuildError::missing_field("generate_welcome_message"))?,
            is_welcome_message_interruptible: self.is_welcome_message_interruptible.ok_or_else(|| BuildError::missing_field("is_welcome_message_interruptible"))?,
            websocket_timeout_sec: self.websocket_timeout_sec,
            listen_only_inbound_enabled: self.listen_only_inbound_enabled.ok_or_else(|| BuildError::missing_field("listen_only_inbound_enabled"))?,
            listen_only_inbound_message: self.listen_only_inbound_message,
            welcome_message: self.welcome_message,
            system_prompt: self.system_prompt.ok_or_else(|| BuildError::missing_field("system_prompt"))?,
            template_variables: self.template_variables.ok_or_else(|| BuildError::missing_field("template_variables"))?,
            tools: self.tools.ok_or_else(|| BuildError::missing_field("tools"))?,
            built_in_tool_configs: self.built_in_tool_configs.ok_or_else(|| BuildError::missing_field("built_in_tool_configs"))?,
            tasks: self.tasks.ok_or_else(|| BuildError::missing_field("tasks"))?,
            generate_no_input_poke_text: self.generate_no_input_poke_text.ok_or_else(|| BuildError::missing_field("generate_no_input_poke_text"))?,
            no_input_poke_sec: self.no_input_poke_sec,
            no_input_poke_text: self.no_input_poke_text.ok_or_else(|| BuildError::missing_field("no_input_poke_text"))?,
            no_input_end_conversation_sec: self.no_input_end_conversation_sec.ok_or_else(|| BuildError::missing_field("no_input_end_conversation_sec"))?,
            default_language: self.default_language.ok_or_else(|| BuildError::missing_field("default_language"))?,
            additional_languages: self.additional_languages.ok_or_else(|| BuildError::missing_field("additional_languages"))?,
            languages: self.languages,
            multilingual_mode: self.multilingual_mode.ok_or_else(|| BuildError::missing_field("multilingual_mode"))?,
            push_to_talk: self.push_to_talk.ok_or_else(|| BuildError::missing_field("push_to_talk"))?,
            intelligence_level: self.intelligence_level.ok_or_else(|| BuildError::missing_field("intelligence_level"))?,
            model: self.model.ok_or_else(|| BuildError::missing_field("model"))?,
            phonic_model: self.phonic_model,
            boosted_keywords: self.boosted_keywords.ok_or_else(|| BuildError::missing_field("boosted_keywords"))?,
            mcp_server_ids: self.mcp_server_ids,
            observability_integrations: self.observability_integrations,
            external_storage_policy: self.external_storage_policy,
            pronunciation_dictionary: self.pronunciation_dictionary.ok_or_else(|| BuildError::missing_field("pronunciation_dictionary"))?,
            min_words_to_interrupt: self.min_words_to_interrupt.ok_or_else(|| BuildError::missing_field("min_words_to_interrupt"))?,
            turn_taking: self.turn_taking.ok_or_else(|| BuildError::missing_field("turn_taking"))?,
            max_conversation_duration_sec: self.max_conversation_duration_sec.ok_or_else(|| BuildError::missing_field("max_conversation_duration_sec"))?,
            detect_voicemail_tone: self.detect_voicemail_tone.ok_or_else(|| BuildError::missing_field("detect_voicemail_tone"))?,
            input_modality: self.input_modality.ok_or_else(|| BuildError::missing_field("input_modality"))?,
            output_modality: self.output_modality.ok_or_else(|| BuildError::missing_field("output_modality"))?,
            welcome_message_delay_ms: self.welcome_message_delay_ms.ok_or_else(|| BuildError::missing_field("welcome_message_delay_ms"))?,
            configuration_endpoint: self.configuration_endpoint,
            inbound_rollout: self.inbound_rollout,
            inbound_rollout_forward_phone_number: self.inbound_rollout_forward_phone_number,
            enable_redaction: self.enable_redaction,
            redaction_entities: self.redaction_entities,
            enable_watermarking: self.enable_watermarking,
            slug: self.slug,
            enable_assistant_backchannel: self.enable_assistant_backchannel,
            assistant_backchannel_aggressiveness: self.assistant_backchannel_aggressiveness,
            integrations: self.integrations,
            data_retention_policy: self.data_retention_policy,
            is_disabled: self.is_disabled.ok_or_else(|| BuildError::missing_field("is_disabled"))?,
        })
    }
}
