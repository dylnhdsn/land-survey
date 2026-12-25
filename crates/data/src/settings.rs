//! What can be set for each project. The settings stand in the project's own record, so each change
//! is a new version with an actor, and no stored record changes (DATA-LAYER.md, 6 and 10).

use serde_json::Value;

use crate::error::{Error, Result};

/// 1 GB, the limit above which a file stays outside, unless the project says otherwise.
const FILE_LIMIT_BYTES: u64 = 1_000_000_000;

/// What agents may read through the agent link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AgentAccess {
    /// Nothing. This is the start.
    None,
    /// All records without the mark `private`.
    WithoutPrivate,
    /// Everything.
    All,
}

impl AgentAccess {
    /// The word in the project's record.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::WithoutPrivate => "without-private",
            Self::All => "all",
        }
    }
}

/// The settings of a project, from the newest version of its record `project-1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Field `agent_access`; `none` when it is missing.
    pub agent_access: AgentAccess,
    /// Field `file_limit_bytes`: a larger file stays where it is. 1 GB when it is missing.
    pub file_limit_bytes: u64,
    /// Field `cloud_folder_allowed`: somebody said yes to a folder that a cloud service keeps in
    /// step. `false` when it is missing.
    pub cloud_folder_allowed: bool,
}

impl Settings {
    /// Reads the three fields; all others belong to the types of DL2.
    pub(crate) fn read(project: &Value) -> Result<Self> {
        let field = |name: &str| project.get(name).filter(|value| !value.is_null());
        let agent_access = match field("agent_access").map(Value::as_str) {
            None | Some(Some("none")) => AgentAccess::None,
            Some(Some("without-private")) => AgentAccess::WithoutPrivate,
            Some(Some("all")) => AgentAccess::All,
            _ => {
                return Err(Error::WrongField {
                    field: "agent_access".into(),
                    expected: "none, without-private or all",
                });
            }
        };
        let file_limit_bytes = match field("file_limit_bytes") {
            None => FILE_LIMIT_BYTES,
            Some(value) => value.as_u64().ok_or(Error::WrongField {
                field: "file_limit_bytes".into(),
                expected: "a whole number of bytes",
            })?,
        };
        let cloud_folder_allowed = match field("cloud_folder_allowed") {
            None => false,
            Some(value) => value.as_bool().ok_or(Error::WrongField {
                field: "cloud_folder_allowed".into(),
                expected: "true or false",
            })?,
        };
        Ok(Self { agent_access, file_limit_bytes, cloud_folder_allowed })
    }

    /// Whether the agent link may hand a record with this body to an agent. It binds the link, not
    /// an agent that starts the program itself (DATA-LAYER.md, 6).
    #[must_use]
    pub fn agent_may_read(&self, body: &Value) -> bool {
        match self.agent_access {
            AgentAccess::None => false,
            // A mark that is not plainly `false` counts as private.
            AgentAccess::WithoutPrivate => {
                matches!(body.get("private"), None | Some(Value::Null | Value::Bool(false)))
            }
            AgentAccess::All => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nothing_is_open_from_the_start() {
        let start = Settings::read(&json!({})).unwrap();
        assert_eq!(start.agent_access, AgentAccess::None);
        assert_eq!(start.file_limit_bytes, 1_000_000_000);
        assert!(!start.cloud_folder_allowed);
        assert!(!start.agent_may_read(&json!({})));
        let some = Settings::read(&json!({"agent_access": "without-private"})).unwrap();
        assert!(some.agent_may_read(&json!({})));
        assert!(!some.agent_may_read(&json!({"private": true})));
        assert!(!some.agent_may_read(&json!({"private": "yes"})));
        assert!(Settings::read(&json!({"agent_access": "All"})).is_err());
        assert!(Settings::read(&json!({"file_limit_bytes": -1})).is_err());
    }
}
