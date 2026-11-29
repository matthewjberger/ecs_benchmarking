// Component fields are payload the ECS stores and moves; they are written on
// spawn and exercised through bevy's storage rather than read via field access.
#![allow(dead_code)]

pub mod add_remove;
pub mod changed_iter;
pub mod frag_iter;
pub mod heavy_compute;
pub mod schedule;
pub mod simple_insert;
pub mod simple_iter;
pub mod spawn_despawn;
pub mod wide_iter;
