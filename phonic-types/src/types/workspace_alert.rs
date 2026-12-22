pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WorkspaceAlert {
    /// Email addresses that receive the alert.
    #[serde(default)]
    pub emails: Vec<String>,
    /// Workspace roles whose members receive the alert.
    #[serde(default)]
    pub roles: Vec<WorkspaceAlertRolesItem>,
    /// User IDs of the workspace members who receive the alert.
    #[serde(default)]
    pub member_user_ids: Vec<String>,
    /// Incremented each time the alert is saved. `0` when it has never been saved.
    #[serde(default)]
    pub version: i64,
}

impl WorkspaceAlert {
    pub fn builder() -> WorkspaceAlertBuilder {
        <WorkspaceAlertBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WorkspaceAlertBuilder {
    emails: Option<Vec<String>>,
    roles: Option<Vec<WorkspaceAlertRolesItem>>,
    member_user_ids: Option<Vec<String>>,
    version: Option<i64>,
}

impl WorkspaceAlertBuilder {
    pub fn emails(mut self, value: Vec<String>) -> Self {
        self.emails = Some(value);
        self
    }

    pub fn roles(mut self, value: Vec<WorkspaceAlertRolesItem>) -> Self {
        self.roles = Some(value);
        self
    }

    pub fn member_user_ids(mut self, value: Vec<String>) -> Self {
        self.member_user_ids = Some(value);
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WorkspaceAlert`].
    /// This method will fail if any of the following fields are not set:
    /// - [`emails`](WorkspaceAlertBuilder::emails)
    /// - [`roles`](WorkspaceAlertBuilder::roles)
    /// - [`member_user_ids`](WorkspaceAlertBuilder::member_user_ids)
    /// - [`version`](WorkspaceAlertBuilder::version)
    pub fn build(self) -> Result<WorkspaceAlert, BuildError> {
        Ok(WorkspaceAlert {
            emails: self.emails.ok_or_else(|| BuildError::missing_field("emails"))?,
            roles: self.roles.ok_or_else(|| BuildError::missing_field("roles"))?,
            member_user_ids: self.member_user_ids.ok_or_else(|| BuildError::missing_field("member_user_ids"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
