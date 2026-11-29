// freecs through `freecs::dynamic::DynWorld`: runtime-registered components,
// typed reference queries, and staged systems. This is the tier Nightshade
// runs on, so it is the one the `freecs` column measures.
//
// Component fields are payload the ECS stores and moves; they are written on
// spawn and exercised through storage rather than read via field access.
#![allow(dead_code)]

pub mod add_remove;
pub mod add_remove_wide;
pub mod frag_iter;
pub mod heavy_compute;
pub mod random_access;
pub mod schedule;
pub mod simple_insert;
pub mod simple_iter;
pub mod spawn_despawn;
pub mod spawn_despawn_wide;
pub mod wide_iter;
