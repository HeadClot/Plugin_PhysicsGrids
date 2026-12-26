# Plugin_PhysicsGrids

The inside of a ship, a train or a lift, simulated as if it stood still while the ship moves and turns.

**State:** a first draft that has not been compiled or tested. It needs the moving frames contract
(`physics_api::frame`) of the physics plugin, which is not published yet.

`pulsar.physics_grids` ("Physics Grids") is a plugin of
[Pulsar-Native](https://github.com/Far-Beyond-Pulsar/Pulsar-Native). Pulsar-Native vendors this repository as a git
submodule at `plugins/vendor/physics_grids`. It needs the physics plugin (`pulsar.physics`), whose simulation it uses.

## Using it

Put a `PhysicsGridComponent` on the ship's object and everything that is inside below it in the hierarchy: the deck,
the crates, the characters. Fly the ship through its `Transform` or with a `RigidBodyComponent`. A crate stays where it
stands and sleeps, and a character walks and jumps as it would in a building, whatever the ship does.

| `PhysicsGridComponent` | |
|---|---|
| `enabled` | off, what is below the object is simulated in the world |
| `gravity` | `Own`: things fall as the next two say. `None`: they float |
| `gravity_direction` | which way they fall, along the ship's own axes |
| `gravity_strength` | how strongly, in m/s² |

What is inside a grid meets only what is inside it. The colliders of the ship's own object are its hull: what is
outside meets them. Those of the objects below it are inside. A `PhysicsGridWallComponent` on an object puts its
colliders on the `Hull`, the `Interior` or `Both`, so one mesh can be the wall on both sides.

Queries (`raycast` and the others) meet both, where they are seen in the world.

## Limits

- Nothing crosses by itself. What is in a grid is what the level, or a script that gives an object another parent,
  put below it. An object that gets another parent keeps its speed.
- What is inside does not feel the ship speed up or turn, and does not push it.
- The ship, and every object above it, must have a scale of 1. A grid does not work inside another grid. The Problems
  panel says so, and the grid is off.
- A joint does not connect the inside with the outside.

## Source layout

| File | Role |
|---|---|
| `src/components.rs` | the two components |
| `src/publish.rs` | the system `pulsar.physics_grids.publish`: components become `physics_api::frame` |
| `src/problems.rs` | what the Problems panel says |
| `src/golden_metadata.rs` | the reflected surface against `tests/expected_registry_snapshot.json` |

The tests with physics are Pulsar-Native's `plugins/installed/tests/physics_grids.rs`.

## License

[Mozilla Public License 2.0](LICENSE).
