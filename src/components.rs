//! The components a level is made with.

use engine_class_derive::{engine_class, world_component};
use glam::Vec3;
use physics_api::frame::{FrameSide, MovingFrame};
use pulsar_reflection::Reflectable;
use serde::{Deserialize, Serialize};

/// How what is in a grid falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Reflectable, Default)]
pub enum GridGravity {
    /// As the grid says, toward its own floor.
    #[default]
    Own,
    /// It floats.
    None,
}

/// Makes everything below this object its inside, simulated in the object's own
/// axes as if it stood still.
#[engine_class(category = "Physics", clone, debug, serialize, deserialize)]
#[category("Grid", category_color = "#5BC0EB")]
#[category("Gravity", category_color = "#9BC53D")]
#[serde(default)]
pub struct PhysicsGridComponent {
    /// Off, what is below the object is simulated in the world, and does not go
    /// along when the object moves by physics.
    #[property(category = "Grid")]
    pub enabled: bool,
    #[property(category = "Gravity")]
    pub gravity: GridGravity,
    /// Which way things fall, along the object's own axes, however it is turned.
    /// Any length. Used with `Own`.
    #[property(step = 0.1, category = "Gravity")]
    pub gravity_direction: [f32; 3],
    /// How strongly, in metres per second squared. Used with `Own`.
    #[property(min = 0.0, max = 1000.0, step = 0.1, category = "Gravity")]
    pub gravity_strength: f32,
}

impl Default for PhysicsGridComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            gravity: GridGravity::Own,
            gravity_direction: [0.0, -1.0, 0.0],
            gravity_strength: 9.81,
        }
    }
}

#[world_component]
impl PhysicsGridComponent {}

impl PhysicsGridComponent {
    /// The frame physics simulates the inside in.
    pub fn frame(&self) -> MovingFrame {
        let gravity = match self.gravity {
            GridGravity::Own => {
                Vec3::from(self.gravity_direction).normalize_or_zero() * self.gravity_strength
            }
            GridGravity::None => Vec3::ZERO,
        };
        MovingFrame { gravity }
    }
}

/// Which side of a grid a wall is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Reflectable, Default)]
pub enum WallSide {
    /// Part of the hull: only what is outside meets it.
    Hull,
    /// Only what is inside meets it.
    Interior,
    /// What is inside and what is outside meet it, each where it is.
    #[default]
    Both,
}

/// Says on which side of a grid the colliders of this object are. Without it
/// those of the grid's own object are its hull, and those below it are inside.
#[engine_class(category = "Physics", clone, debug, serialize, deserialize)]
#[category("Grid", category_color = "#5BC0EB")]
#[serde(default)]
#[derive(Default)]
pub struct PhysicsGridWallComponent {
    /// A collider on a rigid body inside the grid is always inside.
    #[property(category = "Grid")]
    pub side: WallSide,
}

#[world_component]
impl PhysicsGridWallComponent {}

impl PhysicsGridWallComponent {
    pub(crate) fn frame_side(&self) -> FrameSide {
        match self.side {
            WallSide::Hull => FrameSide::Outside,
            WallSide::Interior => FrameSide::Inside,
            WallSide::Both => FrameSide::Both,
        }
    }
}
