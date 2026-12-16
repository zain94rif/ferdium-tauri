use serde::{Deserialize, Serialize};

use crate::service::normalize_optional;
use crate::{DomainError, WorkspaceId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewWorkspace {
    pub name: String,
}

impl NewWorkspace {
    pub fn new(name: &str) -> Result<Self, DomainError> {
        let name = normalize_workspace_name(name)?;
        Ok(Self { name })
    }
}

fn normalize_workspace_name(name: &str) -> Result<String, DomainError> {
    match normalize_optional(Some(name), DomainError::WorkspaceName)? {
        Some(value) => Ok(value),
        None => Err(DomainError::WorkspaceName),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_workspace_name() {
        assert_eq!(NewWorkspace::new("  Pribadi ").unwrap().name, "Pribadi");
    }

    #[test]
    fn rejects_blank_workspace_name() {
        assert_eq!(NewWorkspace::new(" "), Err(DomainError::WorkspaceName));
    }
}
