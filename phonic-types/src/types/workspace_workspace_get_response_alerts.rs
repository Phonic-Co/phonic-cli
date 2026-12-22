pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Alert recipients for the workspace, keyed by alert type.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WorkspaceGetResponseAlerts {
    /// Recipients notified when an agent's configuration endpoint call fails.
    #[serde(default)]
    pub configuration_endpoint_error: WorkspaceAlert,
    /// Recipients notified when the workspace approaches or reaches its concurrent conversations limit.
    #[serde(default)]
    pub workspace_concurrency_limit: WorkspaceAlert,
    /// Recipients notified about billing.
    #[serde(default)]
    pub billing: WorkspaceAlert,
}

impl WorkspaceGetResponseAlerts {
    pub fn builder() -> WorkspaceGetResponseAlertsBuilder {
        <WorkspaceGetResponseAlertsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WorkspaceGetResponseAlertsBuilder {
    configuration_endpoint_error: Option<WorkspaceAlert>,
    workspace_concurrency_limit: Option<WorkspaceAlert>,
    billing: Option<WorkspaceAlert>,
}

impl WorkspaceGetResponseAlertsBuilder {
    pub fn configuration_endpoint_error(mut self, value: WorkspaceAlert) -> Self {
        self.configuration_endpoint_error = Some(value);
        self
    }

    pub fn workspace_concurrency_limit(mut self, value: WorkspaceAlert) -> Self {
        self.workspace_concurrency_limit = Some(value);
        self
    }

    pub fn billing(mut self, value: WorkspaceAlert) -> Self {
        self.billing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WorkspaceGetResponseAlerts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`configuration_endpoint_error`](WorkspaceGetResponseAlertsBuilder::configuration_endpoint_error)
    /// - [`workspace_concurrency_limit`](WorkspaceGetResponseAlertsBuilder::workspace_concurrency_limit)
    /// - [`billing`](WorkspaceGetResponseAlertsBuilder::billing)
    pub fn build(self) -> Result<WorkspaceGetResponseAlerts, BuildError> {
        Ok(WorkspaceGetResponseAlerts {
            configuration_endpoint_error: self.configuration_endpoint_error.ok_or_else(|| BuildError::missing_field("configuration_endpoint_error"))?,
            workspace_concurrency_limit: self.workspace_concurrency_limit.ok_or_else(|| BuildError::missing_field("workspace_concurrency_limit"))?,
            billing: self.billing.ok_or_else(|| BuildError::missing_field("billing"))?,
        })
    }
}
