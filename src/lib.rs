//! Physics grids (`pulsar.physics_grids`): the inside of a ship, a train or a
//! lift, simulated as if it stood still while the ship moves and turns.
//!
//! A [`PhysicsGridComponent`] on the ship makes everything below it in the
//! hierarchy its inside: a crate rests on the deck and sleeps, and a character
//! walks there, through a loop at any speed. What is inside meets only what is
//! inside; the ship itself is simulated outside, as any other object. Colliders
//! below the ship are inside; a [`PhysicsGridWallComponent`] puts one on the
//! outside of the ship, or on both sides.
//!
//! The simulation is the physics plugin's, with Rapier. This plugin says what a
//! grid is, checks that one can work where it is, and publishes it to physics as
//! a moving frame ([`physics_api::frame`]) once a frame ([`PUBLISH`]).
//!
//! Nothing crosses yet: what is in a grid is what the level or a script put
//! below it.

mod components;
mod problems;
mod publish;

#[cfg(test)]
mod golden_metadata;

use engine_backend::scene::{ClassSpec, ComponentsBuilder};
use pulsar_world_registry::systems::COMPONENTS;
use pulsar_world_registry::System;

pub use components::{GridGravity, PhysicsGridComponent, PhysicsGridWallComponent, WallSide};

// The plugin's descriptor (`pulsar-plugin.toml`): linking this crate installs
// the plugin; a project enables it or not (`pulsar_plugins`).
pulsar_plugins::installed!("pulsar-plugin.toml", build);

// This root's text (`locales/`).
#[cfg(feature = "editor")]
rust_i18n::i18n!("locales", fallback = "en");

/// Tells physics which objects carry a frame, before it reads the scene.
pub const PUBLISH: System = System::new("pulsar.physics_grids.publish", publish::run)
    .after(&[COMPONENTS])
    .before(&["pulsar.physics.step"]);

/// Everything the plugin registers.
pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.components()
        .class::<PhysicsGridComponent>(ClassSpec {
            systems: &[PUBLISH],
            ..ClassSpec::default()
        })
        .class::<PhysicsGridWallComponent>(ClassSpec::default());
    #[cfg(feature = "editor")]
    {
        // The property categories, translated where shown (`locales/`).
        pulsar_plugins::translations!(p);
        // The icon the editor shows beside this plugin (Extensions window).
        p.add(pulsar_plugins::PluginIcon {
            origin: p.origin(),
            format: pulsar_plugins::IconFormat::Png,
            bytes: include_bytes!("../icon.png"),
        });
        // What the running level reports (`problems`), translated.
        p.add(pulsar_findings::FindingTranslator {
            origin: p.origin(),
            id: "physics_grids",
            prefix: problems::PREFIX,
            template: |key| rust_i18n::t!(key).into_owned(),
        });
    }
}

// The plugin as a library of its own, loaded by the editor from `plugins/editor`
// (`cargo build -p <this package> --release --features dll`).
#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();
