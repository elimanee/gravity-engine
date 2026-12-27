//! The 3D mode: Sonic and his friends in a 3D world, with the 2D game's
//! physics carried over (see [`player`]), an endless course generated as
//! they run and an open zone to explore, things to drop, throw and blow up
//! (rapier3d), and the characters drawn from a model pack (MD3, loaded at
//! run time from the player's own files) or built from simple shapes. And the
//! same without them: the 3D sandbox (see [`sandbox`]), where the player's
//! own hands ([`hands`]) grab and throw things.

pub mod course;
pub mod figure;
pub mod fx;
pub mod gfx;
pub mod hands;
mod hud;
pub mod md3;
pub mod models;
pub mod phys;
pub mod player;
pub mod sandbox;
pub mod scenery;
pub mod world;
pub mod zone;

/// The 3D worlds there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The endless road.
    Run,
    /// The hills.
    Zone,
    /// The sandbox, with nobody in it.
    Sandbox(sandbox::Scene),
}
