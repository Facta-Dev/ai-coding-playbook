//! The domain events — what happened, in the domain's own words.
//!
//! An event is a fact that already happened. It is immutable, it names
//! the entity it concerns, and it carries the id a consumer
//! deduplicates on. A view-model that reacts to events reacts to *these*,
//! not to a transport frame.

use serde::{Deserialize, Serialize};

use crate::funnel::Stage;
use crate::ids::{LeadId, ProjectId, TenantId};

/// The events the domain emits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DomainEvent {
    /// A lead moved to a new stage.
    LeadStageChanged {
        /// The tenant the change happened in.
        tenant_id: TenantId,
        /// The lead that moved.
        lead_id: LeadId,
        /// The stage it came from.
        from: Stage,
        /// The stage it moved to.
        to: Stage,
    },
    /// A project was created.
    ProjectCreated {
        /// The tenant the project belongs to.
        tenant_id: TenantId,
        /// The project.
        project_id: ProjectId,
        /// The project's name.
        name: String,
    },
}

impl DomainEvent {
    /// The id a consumer deduplicates on.
    ///
    /// It is derived from the event's own content, so the same event
    /// delivered twice over two transports carries the same id.
    #[must_use]
    pub fn event_id(&self) -> String {
        match self {
            Self::LeadStageChanged {
                tenant_id,
                lead_id,
                from,
                to,
            } => format!("{tenant_id}:{lead_id}:{from}->{to}"),
            Self::ProjectCreated {
                tenant_id,
                project_id,
                name,
            } => format!("{tenant_id}:{project_id}:created:{name}"),
        }
    }

    /// The entity the event concerns.
    #[must_use]
    pub fn entity_id(&self) -> &str {
        match self {
            Self::LeadStageChanged { lead_id, .. } => lead_id.as_str(),
            Self::ProjectCreated { project_id, .. } => project_id.as_str(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DomainEvent;
    use crate::funnel::Stage;
    use crate::ids::{LeadId, ProjectId, TenantId};

    #[test]
    fn the_same_event_carries_the_same_id() {
        let event = DomainEvent::LeadStageChanged {
            tenant_id: TenantId::new("t-1").expect("valid id"),
            lead_id: LeadId::new("l-1").expect("valid id"),
            from: Stage::New,
            to: Stage::Contacted,
        };
        assert_eq!(event.event_id(), event.event_id());
        assert_eq!(event.entity_id(), "l-1");
    }

    #[test]
    fn different_events_carry_different_ids() {
        let first = DomainEvent::ProjectCreated {
            tenant_id: TenantId::new("t-1").expect("valid id"),
            project_id: ProjectId::new("p-1").expect("valid id"),
            name: "Atlas".to_string(),
        };
        let second = DomainEvent::ProjectCreated {
            tenant_id: TenantId::new("t-1").expect("valid id"),
            project_id: ProjectId::new("p-2").expect("valid id"),
            name: "Atlas".to_string(),
        };
        assert_ne!(first.event_id(), second.event_id());
    }

    #[test]
    fn the_event_round_trips_through_json() {
        let event = DomainEvent::LeadStageChanged {
            tenant_id: TenantId::new("t-1").expect("valid id"),
            lead_id: LeadId::new("l-1").expect("valid id"),
            from: Stage::New,
            to: Stage::Contacted,
        };
        let text = serde_json::to_string(&event).expect("serialize");
        assert!(text.contains("\"type\":\"lead_stage_changed\""), "{text}");
        let back: DomainEvent = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, event);
    }
}
