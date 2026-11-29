#![allow(dead_code)]

pub mod add_remove;
pub mod changed_iter;
#[cfg(test)]
mod checks;
pub mod deferred_edits;
#[cfg(test)]
mod direct_checks;
pub mod frag_iter;
pub mod heavy_compute;
pub mod schedule;
pub mod simple_insert;
pub mod simple_iter;
pub mod wide_iter;

use hemlock_ecs::later::{spawn, within};
use hemlock_ecs::storage::{Bundle, Storage};

pub fn spawn_batch<B: Bundle + Send + Sync + 'static>(
    storage: &mut Storage,
    bundles: impl IntoIterator<Item = B>,
) {
    within(storage, |later| {
        for bundle in bundles {
            spawn(later, bundle);
        }
    });
}
