pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Alert recipients to update, keyed by alert type. Alert types omitted from this object keep their stored recipients.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWorkspaceRequestAlerts {
    /// Recipients notified when an agent's configuration endpoint call fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration_endpoint_error: Option<WorkspaceAlertUpdate>,
    /// Recipients notified when the workspace approaches or reaches its concurrent conversations limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_concurrency_limit: Option<WorkspaceAlertUpdate>,
    /// Recipients notified about billing. An API key cannot change these recipients; sending values that differ from the stored ones is rejected with a 403.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing: Option<WorkspaceAlertUpdate>,
}

impl UpdateWorkspaceRequestAlerts {
    pub fn builder() -> UpdateWorkspaceRequestAlertsBuilder {
        <UpdateWorkspaceRequestAlertsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkspaceRequestAlertsBuilder {
    configuration_endpoint_error: Option<WorkspaceAlertUpdate>,
    workspace_concurrency_limit: Option<WorkspaceAlertUpdate>,
    billing: Option<WorkspaceAlertUpdate>,
}

impl UpdateWorkspaceRequestAlertsBuilder {
    pub fn configuration_endpoint_error(mut self, value: WorkspaceAlertUpdate) -> Self {
        self.configuration_endpoint_error = Some(value);
        self
    }

    pub fn workspace_concurrency_limit(mut self, value: WorkspaceAlertUpdate) -> Self {
        self.workspace_concurrency_limit = Some(value);
        self
    }

    pub fn billing(mut self, value: WorkspaceAlertUpdate) -> Self {
        self.billing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkspaceRequestAlerts`].
    pub fn build(self) -> Result<UpdateWorkspaceRequestAlerts, BuildError> {
        Ok(UpdateWorkspaceRequestAlerts {
            configuration_endpoint_error: self.configuration_endpoint_error,
            workspace_concurrency_limit: self.workspace_concurrency_limit,
            billing: self.billing,
        })
    }
}
