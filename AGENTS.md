# Plugin_PhysicsGrids

`pulsar.physics_grids`: the inside of a ship, a train or a lift, simulated as if it stood still while the ship moves
and turns. Pulsar-Native vendors this repository at `plugins/vendor/physics_grids`. It builds only inside a
Pulsar-Native checkout (see `README.md`).

The simulation is the physics plugin's: it runs moving frames (`physics_api::frame`) inside its Rapier world. This
plugin holds what a level is made with, and publishes it to physics once a frame. Code that needs Rapier belongs to
the physics plugin, behind that contract; what a grid is, and when it is one, belongs here.

Pulsar-Native's `AGENTS.md` applies. Work on anything that renders loads the `helio-architecture` skill first
(`crates/renderer/helio/.agents/skills/helio-architecture/SKILL.md` in a Pulsar-Native checkout).

## Key commands (from the Pulsar-Native root)

```
cargo test -p physics_grids_plugin --features physics_grids_plugin/editor
cargo test -p installed_plugins --test physics_grids   ships, crates and characters, with physics
cargo test -p installed_plugins                        the installed set and absent plugins
```
