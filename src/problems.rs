//! What is wrong with a level's grids, for the Problems panel and the log.
//!
//! The list is of the last level played: it stays when play ends, to be read.

use std::sync::{Mutex, PoisonError};

use pulsar_findings::{Category, Finding, Message, Severity};
use pulsar_scenedb::{Entity, World};
use pulsar_world_registry::pulsar_scene_model::Name;

const SOURCE: &str = "Physics Grids";
/// What the keys of all messages start with.
pub const PREFIX: &str = "PhysicsGrids.Problem.";

/// Why a grid is off although it is enabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem {
    /// Its object is not as large as it was made.
    Scaled,
    /// Another grid is above it.
    Nested,
}

impl Problem {
    fn finding(self, object: Entity, name: &str) -> Finding {
        let (key, title, detail) = match self {
            Self::Scaled => (
                "scaled",
                Message::new(
                    "PhysicsGrids.Problem.ScaledTitle",
                    "The physics grid of `%{name}` is off: the object is scaled",
                ),
                Message::new(
                    "PhysicsGrids.Problem.ScaledDetail",
                    "The inside of a grid is simulated in metres, so its object and all objects above it must have a scale of 1. Scale the meshes below it instead.",
                ),
            ),
            Self::Nested => (
                "nested",
                Message::new(
                    "PhysicsGrids.Problem.NestedTitle",
                    "The physics grid of `%{name}` is off: it is inside another grid",
                ),
                Message::new(
                    "PhysicsGrids.Problem.NestedDetail",
                    "A grid inside a grid is not simulated yet. What is in it belongs to the outer grid. Move the object out of that grid, or remove one of the two grids.",
                ),
            ),
        };
        Finding::said(
            format!("{key}/{}", object.bits()),
            Category::Project,
            Severity::Warning,
            title.with("name", name),
        )
        .detail_said(detail)
        .subject(name)
    }
}

/// The problems shown last.
static SHOWN: Mutex<Vec<(Entity, Problem)>> = Mutex::new(Vec::new());

/// Show `problems`, all there are in `world`, when they are others than before.
pub fn show(world: &World, mut problems: Vec<(Entity, Problem)>) {
    problems.sort_unstable_by_key(|(object, problem)| (object.bits(), *problem));
    let mut shown = SHOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if *shown == problems {
        return;
    }
    let finding = |&(object, problem): &(Entity, Problem)| {
        let name = world.get::<Name>(object).map_or("", |name| name.0.as_str());
        problem.finding(object, name)
    };
    let findings: Vec<Finding> = problems.iter().map(finding).collect();
    for (one, finding) in problems.iter().zip(&findings) {
        if !shown.contains(one) {
            tracing::warn!("{}. {}", finding.title, finding.detail);
        }
    }
    *shown = problems;
    pulsar_findings::publish(SOURCE, findings);
}
