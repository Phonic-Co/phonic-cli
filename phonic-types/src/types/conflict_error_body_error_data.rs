pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ConflictErrorBodyErrorData {
    /// The stored alerts that conflict with the request, keyed by alert type.
    #[serde(default)]
    pub alerts: HashMap<String, WorkspaceAlert>,
}

impl ConflictErrorBodyErrorData {
    pub fn builder() -> ConflictErrorBodyErrorDataBuilder {
        <ConflictErrorBodyErrorDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConflictErrorBodyErrorDataBuilder {
    alerts: Option<HashMap<String, WorkspaceAlert>>,
}

impl ConflictErrorBodyErrorDataBuilder {
    pub fn alerts(mut self, value: HashMap<String, WorkspaceAlert>) -> Self {
        self.alerts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConflictErrorBodyErrorData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`alerts`](ConflictErrorBodyErrorDataBuilder::alerts)
    pub fn build(self) -> Result<ConflictErrorBodyErrorData, BuildError> {
        Ok(ConflictErrorBodyErrorData {
            alerts: self.alerts.ok_or_else(|| BuildError::missing_field("alerts"))?,
        })
    }
}
