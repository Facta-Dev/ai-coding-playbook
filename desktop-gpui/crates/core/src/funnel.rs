//! The funnel and its stage rules.
//!
//! A lead moves through a fixed set of stages. The rules about which
//! moves are legal live here, in the domain — never in a form, never in
//! the storage. A view-model that changes a stage calls
//! [`Funnel::transition`] and gets either a new lead or a
//! [`TransitionError`].
//!
//! The stages are ordered: a lead moves forward, or it is lost. A lead
//! never moves backwards, because a stage is a fact about the pipeline,
//! not a preference.

use serde::{Deserialize, Serialize};

use crate::ids::{LeadId, ProjectId};

/// A stage in the pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// A lead that has just arrived.
    New,
    /// A lead that has been contacted.
    Contacted,
    /// A lead that showed interest.
    Qualified,
    /// A lead that became a customer.
    Won,
    /// A lead that did not convert.
    Lost,
}

impl Stage {
    /// The wire spelling of the stage.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Contacted => "contacted",
            Self::Qualified => "qualified",
            Self::Won => "won",
            Self::Lost => "lost",
        }
    }

    /// Parse a wire spelling back into the stage.
    /// Parse a wire spelling back.
    ///
    /// An unknown spelling returns `None`: a newer producer may send a
    /// value this build does not know, and that is a version difference,
    /// not an error.
    #[must_use]
    pub fn parse(stage: &str) -> Option<Self> {
        match stage {
            "new" => Some(Self::New),
            "contacted" => Some(Self::Contacted),
            "qualified" => Some(Self::Qualified),
            "won" => Some(Self::Won),
            "lost" => Some(Self::Lost),
            _ => None,
        }
    }

    /// Whether the stage is a terminal one.
    ///
    /// A won or lost lead is done; it leaves the pipeline.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Won | Self::Lost)
    }
}

/// Why a stage transition was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransitionError {
    /// The lead is already in a terminal stage.
    #[error("the lead is already in a terminal stage")]
    AlreadyTerminal,
    /// The stage did not change.
    #[error("the lead is already in that stage")]
    NoChange,
    /// The stage moved backwards.
    #[error("a lead cannot move back to an earlier stage")]
    Backwards,
}

impl std::fmt::Display for Stage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A lead in the pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lead {
    /// The lead's id.
    pub id: LeadId,
    /// The lead's name.
    pub name: String,
    /// The stage the lead is in.
    pub stage: Stage,
    /// The value of the lead, in the smallest currency unit.
    pub value_cents: u64,
}

/// A funnel: the stages a lead moves through, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Funnel {
    /// The project the funnel belongs to.
    pub project_id: ProjectId,
    /// The funnel's name.
    pub name: String,
    /// The ordered stages.
    pub stages: Vec<Stage>,
}

impl Funnel {
    /// A funnel with the standard stage order.
    #[must_use]
    pub fn new(project_id: ProjectId, name: impl Into<String>) -> Self {
        Self {
            project_id,
            name: name.into(),
            stages: vec![Stage::New, Stage::Contacted, Stage::Qualified],
        }
    }

    /// Whether the lead may move to the stage.
    ///
    /// A move is legal when the stage is in the funnel, the lead is not
    /// already terminal, and the move is forward (or to `Lost`, which is
    /// always allowed — a lead can be lost from any stage).
    pub fn can_transition(&self, lead: &Lead, target: Stage) -> Result<(), TransitionError> {
        if lead.stage.is_terminal() {
            return Err(TransitionError::AlreadyTerminal);
        }
        if lead.stage == target {
            return Err(TransitionError::NoChange);
        }
        if target == Stage::Lost {
            return Ok(());
        }
        if !self.stages.contains(&target) {
            return Err(TransitionError::Backwards);
        }
        let from_position = self
            .stages
            .iter()
            .position(|stage| *stage == lead.stage)
            .unwrap_or(0);
        let to_position = self
            .stages
            .iter()
            .position(|stage| *stage == target)
            .unwrap_or(0);
        if to_position < from_position {
            return Err(TransitionError::Backwards);
        }
        Ok(())
    }

    /// Move the lead to the stage.
    ///
    /// The returned lead is a new value: the domain never mutates in
    /// place, so a rejected transition leaves the original untouched.
    pub fn transition(&self, lead: &Lead, target: Stage) -> Result<Lead, TransitionError> {
        self.can_transition(lead, target)?;
        Ok(Lead {
            stage: target,
            ..lead.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Funnel, Lead, Stage, TransitionError};
    use crate::ids::{LeadId, ProjectId};

    fn funnel() -> Funnel {
        Funnel::new(ProjectId::new("p-1").expect("valid id"), "Inbound")
    }

    fn lead(stage: Stage) -> Lead {
        Lead {
            id: LeadId::new("l-1").expect("valid id"),
            name: "Ada".to_string(),
            stage,
            value_cents: 1_000,
        }
    }

    #[test]
    fn a_lead_moves_forward() {
        let moved = funnel()
            .transition(&lead(Stage::New), Stage::Contacted)
            .expect("a forward move is legal");
        assert_eq!(moved.stage, Stage::Contacted);
        assert_eq!(moved.id, lead(Stage::New).id);
    }

    #[test]
    fn a_lead_never_moves_backwards() {
        assert_eq!(
            funnel().transition(&lead(Stage::Qualified), Stage::New),
            Err(TransitionError::Backwards)
        );
    }

    #[test]
    fn a_terminal_lead_stays_terminal() {
        assert_eq!(
            funnel().transition(&lead(Stage::Won), Stage::Contacted),
            Err(TransitionError::AlreadyTerminal)
        );
        assert_eq!(
            funnel().transition(&lead(Stage::Lost), Stage::Qualified),
            Err(TransitionError::AlreadyTerminal)
        );
    }

    #[test]
    fn the_same_stage_is_not_a_transition() {
        assert_eq!(
            funnel().transition(&lead(Stage::New), Stage::New),
            Err(TransitionError::NoChange)
        );
    }

    #[test]
    fn a_lead_can_be_lost_from_any_stage() {
        let lost = funnel()
            .transition(&lead(Stage::Qualified), Stage::Lost)
            .expect("a lead can always be lost");
        assert_eq!(lost.stage, Stage::Lost);
        assert!(lost.stage.is_terminal());
    }

    #[test]
    fn a_stage_outside_the_funnel_is_refused() {
        let funnel = Funnel {
            stages: vec![Stage::New],
            ..funnel()
        };
        assert_eq!(
            funnel.transition(&lead(Stage::New), Stage::Qualified),
            Err(TransitionError::Backwards)
        );
    }

    #[test]
    fn the_stage_spelling_round_trips() {
        for stage in [
            Stage::New,
            Stage::Contacted,
            Stage::Qualified,
            Stage::Won,
            Stage::Lost,
        ] {
            assert_eq!(
                Stage::parse(stage.as_str()),
                Some(stage),
                "{stage} must round-trip"
            );
        }
        assert_eq!(Stage::parse("nope"), None);
    }
}
