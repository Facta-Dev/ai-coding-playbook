//! The project and the campaign — the aggregates the slice owns.
//!
//! The invariants live here, in the domain: a project has a name, a
//! project is not deleted while it holds an open campaign, and a campaign
//! has a budget. A view-model that wants to break one of those rules
//! calls the rule, not the database.

use serde::{Deserialize, Serialize};

use crate::ids::ProjectId;

/// The state a project is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    /// The project is live.
    Active,
    /// The project is closed but readable.
    Archived,
    /// The project is soft-deleted.
    Deleted,
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl ProjectStatus {
    /// The wire spelling of the status.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Deleted => "deleted",
        }
    }

    /// Parse a wire spelling back into the status.
    #[must_use]
    pub fn parse(status: &str) -> Option<Self> {
        match status {
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            "deleted" => Some(Self::Deleted),
            _ => None,
        }
    }
}

/// The state a campaign is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampaignStatus {
    /// The campaign is running.
    Running,
    /// The campaign is paused.
    Paused,
    /// The campaign is over.
    Finished,
}

/// Why a project rule was broken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProjectError {
    /// The name was empty.
    #[error("a project must have a name")]
    MissingName,
    /// The budget was negative.
    #[error("a campaign budget must not be negative")]
    NegativeBudget,
    /// The project still holds an open campaign.
    #[error("the project still holds an open campaign")]
    HasOpenCampaign,
    /// The project is deleted and cannot change.
    #[error("the project is deleted")]
    Deleted,
}

/// A project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    /// The project's id.
    pub id: ProjectId,
    /// The project's name.
    pub name: String,
    /// The project's status.
    pub status: ProjectStatus,
    /// The project this project belongs to, when it is a sub-project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<ProjectId>,
}

impl Project {
    /// A project, if it satisfies the rules.
    pub fn new(id: ProjectId, name: impl Into<String>) -> Result<Self, ProjectError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ProjectError::MissingName);
        }
        Ok(Self {
            id,
            name,
            status: ProjectStatus::Active,
            parent_id: None,
        })
    }

    /// Archive the project.
    ///
    /// A deleted project cannot be archived again.
    pub fn archive(&mut self) -> Result<(), ProjectError> {
        if self.status == ProjectStatus::Deleted {
            return Err(ProjectError::Deleted);
        }
        self.status = ProjectStatus::Archived;
        Ok(())
    }

    /// Whether the project may be deleted, given the campaigns it holds.
    ///
    /// A project with an open campaign is not deletable: the alternative
    /// is a campaign pointing at a project that no longer exists.
    pub fn may_delete(campaigns: &[Campaign]) -> Result<(), ProjectError> {
        if campaigns.iter().any(Campaign::is_open) {
            return Err(ProjectError::HasOpenCampaign);
        }
        Ok(())
    }
}

/// A campaign inside a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campaign {
    /// The campaign's id.
    pub id: ProjectId,
    /// The project the campaign belongs to.
    pub project_id: ProjectId,
    /// The campaign's name.
    pub name: String,
    /// The campaign's status.
    pub status: CampaignStatus,
    /// The campaign's budget, in the smallest currency unit.
    pub budget_cents: i64,
}

impl Campaign {
    /// A campaign, if it satisfies the rules.
    pub fn new(
        id: ProjectId,
        project_id: ProjectId,
        name: impl Into<String>,
        budget_cents: i64,
    ) -> Result<Self, ProjectError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ProjectError::MissingName);
        }
        if budget_cents < 0 {
            return Err(ProjectError::NegativeBudget);
        }
        Ok(Self {
            id,
            project_id,
            name,
            status: CampaignStatus::Running,
            budget_cents,
        })
    }

    /// Whether the campaign still counts as open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        matches!(
            self.status,
            CampaignStatus::Running | CampaignStatus::Paused
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Campaign, CampaignStatus, Project, ProjectError, ProjectStatus};
    use crate::ids::ProjectId;

    fn id(value: &str) -> ProjectId {
        ProjectId::new(value).expect("valid id")
    }

    #[test]
    fn a_project_needs_a_name() {
        assert_eq!(
            Project::new(id("p-1"), "  "),
            Err(ProjectError::MissingName)
        );
        assert!(Project::new(id("p-1"), "Atlas").is_ok());
    }

    #[test]
    fn a_deleted_project_cannot_be_archived() {
        let mut project = Project::new(id("p-1"), "Atlas").expect("valid project");
        project.status = ProjectStatus::Deleted;
        assert_eq!(project.archive(), Err(ProjectError::Deleted));
    }

    #[test]
    fn archiving_moves_the_project_to_archived() {
        let mut project = Project::new(id("p-1"), "Atlas").expect("valid project");
        project.archive().expect("a live project can be archived");
        assert_eq!(project.status, ProjectStatus::Archived);
    }

    #[test]
    fn a_campaign_budget_must_not_be_negative() {
        assert_eq!(
            Campaign::new(id("c-1"), id("p-1"), "Q1", -1),
            Err(ProjectError::NegativeBudget)
        );
    }

    #[test]
    fn a_project_with_an_open_campaign_may_not_be_deleted() {
        let campaign = Campaign::new(id("c-1"), id("p-1"), "Q1", 100).expect("valid campaign");
        assert_eq!(
            Project::may_delete(std::slice::from_ref(&campaign)),
            Err(ProjectError::HasOpenCampaign)
        );

        let finished = Campaign {
            status: CampaignStatus::Finished,
            ..campaign
        };
        assert!(Project::may_delete(&[finished]).is_ok());
    }

    #[test]
    fn the_status_spelling_round_trips() {
        for status in [
            ProjectStatus::Active,
            ProjectStatus::Archived,
            ProjectStatus::Deleted,
        ] {
            assert_eq!(
                ProjectStatus::parse(status.as_str()),
                Some(status),
                "{status} must round-trip"
            );
        }
        assert_eq!(ProjectStatus::parse("nope"), None);
    }
}
