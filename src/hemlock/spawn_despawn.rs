use cgmath::*;
use hemlock_ecs::entity::Entity;
use hemlock_ecs::storage::{Storage, despawn, forget_removals, spawn_with};
use hemlock_ecs::system::System;

#[derive(Clone, Copy)]
struct Transform(Matrix4<f32>);

#[derive(Clone, Copy)]
struct Position(Vector3<f32>);

#[derive(Clone, Copy)]
struct Rotation(Vector3<f32>);

#[derive(Clone, Copy)]
struct Velocity(Vector3<f32>);

pub struct Benchmark(Storage, Vec<Entity>, usize);

impl Benchmark {
    pub fn setup() -> Self {
        Self::sized(10_000)
    }

    pub fn sized(count: usize) -> Self {
        let mut bench = Self(Storage::default(), Vec::with_capacity(count), count);
        bench.run();
        bench
    }

    pub fn run(&mut self) {
        self.1.clear();
        for _ in 0..self.2 {
            self.1.push(spawn_with(
                &mut self.0,
                (
                    Transform(Matrix4::from_scale(1.0)),
                    Position(Vector3::unit_x()),
                    Rotation(Vector3::unit_x()),
                    Velocity(Vector3::unit_x()),
                ),
            ));
        }

        for &entity in &self.1 {
            despawn(&mut self.0, entity);
        }

        forget_removals(&mut self.0, std::iter::empty::<&System>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hemlock_ecs::storage::{living, query};

    #[test]
    fn spawns_then_despawns_every_entity() {
        let mut bench = Benchmark::setup();
        assert_eq!(bench.1.len(), 10_000);
        assert_eq!(living(&bench.0).len(), 0);

        bench.run();

        assert_eq!(bench.1.len(), 10_000);
        assert_eq!(living(&bench.0).len(), 0);
        assert_eq!(query::<&Position>(&bench.0).count(), 0);
    }

    #[test]
    fn a_spawned_entity_holds_its_four_components() {
        let mut storage = Storage::default();
        let entity = spawn_with(
            &mut storage,
            (
                Transform(Matrix4::from_scale(1.0)),
                Position(Vector3::unit_x()),
                Rotation(Vector3::unit_x()),
                Velocity(Vector3::unit_x()),
            ),
        );
        assert_eq!(living(&storage), vec![entity]);
        assert_eq!(query::<&Transform>(&storage).count(), 1);
        assert_eq!(query::<&Rotation>(&storage).count(), 1);
        assert_eq!(query::<&Velocity>(&storage).count(), 1);
    }
}
