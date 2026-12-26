#![doc = include_str!("../README.md")]

pub mod bodies;
pub mod drag;
pub mod rest;
pub mod roles;
pub mod sampler;
mod shifter;

#[cfg(all(test, feature = "engine"))]
mod tests;

pub use bodies::{Bodies, Body, BodyId, BodySource, Keys, SceneBodies};
pub use drag::Grab;
pub use rest::Rest;
pub use roles::{Roles, role_of};
pub use sampler::Sample;
pub use shifter::{Shifter, ShifterSettings};
