pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Voice {
    /// The voice ID.
    #[serde(default)]
    pub id: String,
    /// The voice name.
    #[serde(default)]
    pub name: String,
    /// The voice description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Presigned URL to the voice sample audio file. Expires in 7 days.
    #[serde(default)]
    pub audio_url: String,
    /// The voice's gender. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<VoiceGender>,
    /// The voice's accent. `null` when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    /// Tags describing the voice's style.
    #[serde(default)]
    pub style_tags: Vec<String>,
    /// How well the voice speaks each language, keyed by language code: `1` supported, `2` proficient, `3` fluent, `4` native. Languages that are not listed are unrated.
    #[serde(default)]
    pub language_proficiency: HashMap<String, i64>,
}

impl Voice {
    pub fn builder() -> VoiceBuilder {
        <VoiceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VoiceBuilder {
    id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    audio_url: Option<String>,
    gender: Option<VoiceGender>,
    accent: Option<String>,
    style_tags: Option<Vec<String>>,
    language_proficiency: Option<HashMap<String, i64>>,
}

impl VoiceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn audio_url(mut self, value: impl Into<String>) -> Self {
        self.audio_url = Some(value.into());
        self
    }

    pub fn gender(mut self, value: VoiceGender) -> Self {
        self.gender = Some(value);
        self
    }

    pub fn accent(mut self, value: impl Into<String>) -> Self {
        self.accent = Some(value.into());
        self
    }

    pub fn style_tags(mut self, value: Vec<String>) -> Self {
        self.style_tags = Some(value);
        self
    }

    pub fn language_proficiency(mut self, value: HashMap<String, i64>) -> Self {
        self.language_proficiency = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Voice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](VoiceBuilder::id)
    /// - [`name`](VoiceBuilder::name)
    /// - [`audio_url`](VoiceBuilder::audio_url)
    /// - [`style_tags`](VoiceBuilder::style_tags)
    /// - [`language_proficiency`](VoiceBuilder::language_proficiency)
    pub fn build(self) -> Result<Voice, BuildError> {
        Ok(Voice {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description,
            audio_url: self.audio_url.ok_or_else(|| BuildError::missing_field("audio_url"))?,
            gender: self.gender,
            accent: self.accent,
            style_tags: self.style_tags.ok_or_else(|| BuildError::missing_field("style_tags"))?,
            language_proficiency: self.language_proficiency.ok_or_else(|| BuildError::missing_field("language_proficiency"))?,
        })
    }
}
