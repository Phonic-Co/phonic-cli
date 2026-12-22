pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How the agent replies. `"speech"` streams synthesized audio; `"text"` sends `audio_chunk` messages with text and an empty `audio`. Cannot change during a conversation. Must match `input_modality`. Defaults to the agent's `output_modality`, or `"speech"`. `"text"` is enabled only by request; see `input_modality`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConfigOptionsOutputModality {
    Speech,
    Text,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ConfigOptionsOutputModality {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Speech => serializer.serialize_str("speech"),
            Self::Text => serializer.serialize_str("text"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ConfigOptionsOutputModality {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "speech" => Ok(Self::Speech),
            "text" => Ok(Self::Text),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ConfigOptionsOutputModality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Speech => write!(f, "speech"),
            Self::Text => write!(f, "text"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
