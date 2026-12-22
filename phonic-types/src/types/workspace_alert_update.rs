pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WorkspaceAlertUpdate {
    /// Email addresses that receive the alert. Must be unique. Replaces the stored list.
    #[serde(default)]
    pub emails: Vec<String>,
    /// Workspace roles whose members receive the alert. Must be unique. Omit to keep the stored roles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<WorkspaceAlertUpdateRolesItem>>,
    /// User IDs of the workspace members who receive the alert. Must be unique. Omit to keep the stored members.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_user_ids: Option<Vec<String>>,
    /// The `version` you last read. If the alert was saved since then, the request is rejected with a 409 and nothing is updated. Omit to skip this check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
}

impl WorkspaceAlertUpdate {
    pub fn builder() -> WorkspaceAlertUpdateBuilder {
        <WorkspaceAlertUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WorkspaceAlertUpdateBuilder {
    emails: Option<Vec<String>>,
    roles: Option<Vec<WorkspaceAlertUpdateRolesItem>>,
    member_user_ids: Option<Vec<String>>,
    version: Option<i64>,
}

impl WorkspaceAlertUpdateBuilder {
    pub fn emails(mut self, value: Vec<String>) -> Self {
        self.emails = Some(value);
        self
    }

    pub fn roles(mut self, value: Vec<WorkspaceAlertUpdateRolesItem>) -> Self {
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

    /// Consumes the builder and constructs a [`WorkspaceAlertUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`emails`](WorkspaceAlertUpdateBuilder::emails)
    pub fn build(self) -> Result<WorkspaceAlertUpdate, BuildError> {
        Ok(WorkspaceAlertUpdate {
            emails: self.emails.ok_or_else(|| BuildError::missing_field("emails"))?,
            roles: self.roles,
            member_user_ids: self.member_user_ids,
            version: self.version,
        })
    }
}
