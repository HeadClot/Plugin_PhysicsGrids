//! Grids become moving frames ([`physics_api::frame`]).
//!
//! Once a frame, before physics reads the scene. Only what differs is written,
//! so a level at rest changes nothing and physics reads nothing again.

use std::collections::HashMap;

use physics_api::frame::{set_frame, set_side, FrameSide, MovingFrame};
use pulsar_scenedb::{Component, Entity, World};
use pulsar_world_registry::pulsar_scene_model::components::Parent;
use pulsar_world_registry::pulsar_scene_model::hierarchy_transform::{world_matrix_of, MAX_DEPTH};
use pulsar_world_registry::pulsar_scene_model::ComponentOwner;
use pulsar_world_registry::systems::SystemContext;

use crate::components::{PhysicsGridComponent, PhysicsGridWallComponent};
use crate::problems::{self, Problem};

/// The frame of this object is this plugin's to take away.
struct Framed;
/// So is what says which side it is on.
struct Sided;

/// A larger or smaller object than this has no frame.
const SCALE_ERROR: f64 = 1.0e-3;

pub fn run(cx: &mut SystemContext<'_>) {
    profiling::profile_scope!("PhysicsGrids::Publish");
    publish(cx.world);
}

/// `value` of each enabled `C`, by its object.
fn wanted<C: Component, T>(world: &World, value: impl Fn(&C) -> Option<T>) -> HashMap<Entity, T> {
    let all = world.query::<(&C, &ComponentOwner)>();
    let enabled = all.filter(|(_, (_, link))| link.is_enabled());
    enabled
        .filter_map(|(_, (component, link))| Some((link.entity(), value(component)?)))
        .collect()
}

/// The objects marked `M` that `keeps` does not hold, which lose the mark.
fn left<M: Component, T>(world: &mut World, keeps: &HashMap<Entity, T>) -> Vec<Entity> {
    let marked = world.query::<&M>().map(|(object, _)| object);
    let left: Vec<Entity> = marked.filter(|one| !keeps.contains_key(one)).collect();
    for &object in &left {
        world.remove::<M>(object);
    }
    left
}

pub fn publish(world: &mut World) {
    let grids = wanted(world, |grid: &PhysicsGridComponent| {
        grid.enabled.then(|| grid.frame())
    });
    let mut problems = Vec::new();
    let mut frames: HashMap<Entity, MovingFrame> = HashMap::new();
    for (&object, &frame) in &grids {
        if let Some(problem) = problem(world, object, &grids) {
            problems.push((object, problem));
        } else {
            frames.insert(object, frame);
        }
    }
    problems::show(world, problems);
    for object in left::<Framed, _>(world, &frames) {
        set_frame(world, object, None);
    }
    for (object, frame) in frames {
        set_frame(world, object, Some(frame));
        if world.get::<Framed>(object).is_none() {
            world.insert(object, Framed);
        }
    }

    let sides: HashMap<Entity, FrameSide> = wanted(world, |wall: &PhysicsGridWallComponent| {
        Some(wall.frame_side())
    });
    for object in left::<Sided, _>(world, &sides) {
        set_side(world, object, None);
    }
    for (object, side) in sides {
        set_side(world, object, Some(side));
        if world.get::<Sided>(object).is_none() {
            world.insert(object, Sided);
        }
    }
}

/// Why the grid of `object` cannot work.
fn problem(world: &World, object: Entity, grids: &HashMap<Entity, MovingFrame>) -> Option<Problem> {
    let (scale, ..) = world_matrix_of(world, object)?.to_scale_rotation_translation();
    if (scale.abs() - 1.0).abs().max_element() > SCALE_ERROR {
        return Some(Problem::Scaled);
    }
    let mut at = object;
    for _ in 0..MAX_DEPTH {
        at = world.get::<Parent>(at)?.0;
        if grids.contains_key(&at) {
            return Some(Problem::Nested);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use pulsar_world_registry::pulsar_scene_model::attachments::{self, NewInstance};
    use pulsar_world_registry::pulsar_scene_model::{SceneWorldExt, SpawnObject, TransformValue};

    use super::*;
    use crate::components::{GridGravity, WallSide};

    fn object(world: &mut World, parent: Option<Entity>, scale: f32) -> Entity {
        let at = TransformValue {
            scale: [scale; 3],
            ..TransformValue::default()
        };
        let object = SpawnObject::new("o").with_parent(parent);
        world.spawn_object(object.with_transform(at)).unwrap()
    }

    fn attach<T: Component>(world: &mut World, object: Entity, value: T) -> Entity {
        let new = NewInstance::new("test");
        let instance = attachments::spawn_instance(world, object, new).unwrap();
        world.insert(instance, value);
        instance
    }

    fn frame(world: &World, object: Entity) -> Option<Vec3> {
        world.get::<MovingFrame>(object).map(|frame| frame.gravity)
    }

    #[test]
    fn a_grid_is_a_frame_while_it_is_on() {
        let mut world = World::new();
        let ship = object(&mut world, None, 1.0);
        let grid = attach(&mut world, ship, PhysicsGridComponent::default());
        publish(&mut world);
        assert_eq!(frame(&world, ship), Some(Vec3::NEG_Y * 9.81));
        let mut edited = world.get_mut::<PhysicsGridComponent>(grid).unwrap();
        edited.gravity_direction = [3.0, 0.0, 0.0];
        edited.gravity_strength = 2.0;
        drop(edited);
        publish(&mut world);
        assert_eq!(frame(&world, ship), Some(Vec3::X * 2.0));
        let mut edited = world.get_mut::<PhysicsGridComponent>(grid).unwrap();
        edited.gravity = GridGravity::None;
        drop(edited);
        publish(&mut world);
        assert_eq!(frame(&world, ship), Some(Vec3::ZERO));
        world.get_mut::<PhysicsGridComponent>(grid).unwrap().enabled = false;
        publish(&mut world);
        assert_eq!(frame(&world, ship), None);
        assert!(world.get::<Framed>(ship).is_none());
    }

    /// Physics reads what changed: a frame in which nothing did must not write.
    #[test]
    fn a_level_at_rest_writes_nothing() {
        let mut world = World::new();
        let ship = object(&mut world, None, 1.0);
        attach(&mut world, ship, PhysicsGridComponent::default());
        attach(&mut world, ship, PhysicsGridWallComponent::default());
        publish(&mut world);
        let mut frames = world.open_change_cursor::<MovingFrame>();
        let mut sides = world.open_change_cursor::<FrameSide>();
        publish(&mut world);
        let mut changes = Vec::new();
        world.read_changes(&mut frames, &mut changes);
        world.read_changes(&mut sides, &mut changes);
        assert!(changes.is_empty(), "{}", changes.len());
    }

    #[test]
    fn a_grid_that_is_scaled_or_in_another_is_none() {
        let mut world = World::new();
        let large = object(&mut world, None, 2.0);
        attach(&mut world, large, PhysicsGridComponent::default());
        let ship = object(&mut world, None, 1.0);
        let grid = attach(&mut world, ship, PhysicsGridComponent::default());
        let room = object(&mut world, Some(ship), 1.0);
        let lift = object(&mut world, Some(room), 1.0);
        attach(&mut world, lift, PhysicsGridComponent::default());
        publish(&mut world);
        let framed = [large, ship, lift].map(|one| frame(&world, one).is_some());
        assert_eq!(framed, [false, true, false]);
        let grids = [
            (large, MovingFrame::default()),
            (ship, MovingFrame::default()),
        ];
        let grids = HashMap::from(grids);
        assert_eq!(problem(&world, large, &grids), Some(Problem::Scaled));
        assert_eq!(problem(&world, lift, &grids), Some(Problem::Nested));
        // The outer one goes, and the inner one works.
        world.get_mut::<PhysicsGridComponent>(grid).unwrap().enabled = false;
        publish(&mut world);
        let framed = [large, ship, lift].map(|one| frame(&world, one).is_some());
        assert_eq!(framed, [false, false, true]);
    }

    #[test]
    fn a_wall_says_its_side_until_it_is_removed() {
        let mut world = World::new();
        let wall = object(&mut world, None, 1.0);
        let side = |side| PhysicsGridWallComponent { side };
        let instance = attach(&mut world, wall, side(WallSide::Hull));
        publish(&mut world);
        let is = |world: &World| world.get::<FrameSide>(wall).copied();
        assert_eq!(is(&world), Some(FrameSide::Outside));
        world.insert(instance, side(WallSide::Both));
        publish(&mut world);
        assert_eq!(is(&world), Some(FrameSide::Both));
        world.remove::<PhysicsGridWallComponent>(instance);
        publish(&mut world);
        assert_eq!(is(&world), None);
    }
}
