use hemlock_ecs::entity::Entity;
use hemlock_ecs::storage::{Storage, get, get_mut, spawn_with};

#[derive(Clone, Copy)]
struct Position([f32; 3]);

#[derive(Clone, Copy)]
struct Velocity([f32; 3]);

pub struct Benchmark(Storage, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut storage = Storage::default();
        let entities = (0..10_000)
            .map(|_| spawn_with(&mut storage, (Position([0.0; 3]), Velocity([1.0; 3]))))
            .collect();

        Self(storage, crate::shuffled(entities))
    }

    pub fn run(&mut self) {
        for &entity in &self.1 {
            let Some(velocity) = get::<Velocity>(&self.0, entity).copied() else {
                continue;
            };
            if let Some(mut position) = get_mut::<Position>(&mut self.0, entity) {
                position.0[0] += velocity.0[0];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hemlock_ecs::storage::query;

    #[test]
    fn run_moves_every_position_one_time() {
        let mut bench = Benchmark::setup();

        bench.run();
        bench.run();

        assert_eq!(query::<&Position>(&bench.0).count(), 10_000);
        assert!(query::<&Position>(&bench.0).all(|(_, position)| position.0 == [2.0, 0.0, 0.0]));
    }
}
