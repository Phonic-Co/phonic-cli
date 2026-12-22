pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatermarkDetectionResult {
    /// `true` if Phonic's watermark was found in the file.
    #[serde(default)]
    pub watermark_detected: bool,
}

impl WatermarkDetectionResult {
    pub fn builder() -> WatermarkDetectionResultBuilder {
        <WatermarkDetectionResultBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatermarkDetectionResultBuilder {
    watermark_detected: Option<bool>,
}

impl WatermarkDetectionResultBuilder {
    pub fn watermark_detected(mut self, value: bool) -> Self {
        self.watermark_detected = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatermarkDetectionResult`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watermark_detected`](WatermarkDetectionResultBuilder::watermark_detected)
    pub fn build(self) -> Result<WatermarkDetectionResult, BuildError> {
        Ok(WatermarkDetectionResult {
            watermark_detected: self.watermark_detected.ok_or_else(|| BuildError::missing_field("watermark_detected"))?,
        })
    }
}
