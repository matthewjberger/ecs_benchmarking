use hemlock_ecs::entity::Entity;
use hemlock_ecs::storage::{Storage, despawn, forget_removals, spawn_with};
use hemlock_ecs::system::System;

macro_rules! parts {
    ($($name:ident),+) => {
        $(
            #[derive(Clone, Copy)]
            struct $name([f32; 3]);
        )+
    };
}

parts!(Part0, Part1, Part2, Part3, Part4, Part5, Part6, Part7);

pub struct Benchmark(Storage, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut bench = Self(Storage::default(), Vec::with_capacity(10_000));
        bench.run();
        bench
    }

    pub fn run(&mut self) {
        self.1.clear();
        for _ in 0..10_000 {
            self.1.push(spawn_with(
                &mut self.0,
                (
                    Part0([1.0; 3]),
                    Part1([1.0; 3]),
                    Part2([1.0; 3]),
                    Part3([1.0; 3]),
                    Part4([1.0; 3]),
                    Part5([1.0; 3]),
                    Part6([1.0; 3]),
                    Part7([1.0; 3]),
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
    use hemlock_ecs::storage::{get, living, query};

    #[test]
    fn spawns_then_despawns_every_entity() {
        let mut bench = Benchmark::setup();
        bench.run();

        assert_eq!(bench.1.len(), 10_000);
        assert_eq!(living(&bench.0).len(), 0);
        assert_eq!(query::<&Part7>(&bench.0).count(), 0);
    }

    #[test]
    fn a_spawned_entity_holds_each_of_its_eight_components() {
        let mut storage = Storage::default();
        let entity = spawn_with(
            &mut storage,
            (
                Part0([0.0; 3]),
                Part1([1.0; 3]),
                Part2([2.0; 3]),
                Part3([3.0; 3]),
                Part4([4.0; 3]),
                Part5([5.0; 3]),
                Part6([6.0; 3]),
                Part7([7.0; 3]),
            ),
        );
        assert_eq!(
            get::<Part0>(&storage, entity).map(|part| part.0),
            Some([0.0; 3])
        );
        assert_eq!(
            get::<Part3>(&storage, entity).map(|part| part.0),
            Some([3.0; 3])
        );
        assert_eq!(
            get::<Part7>(&storage, entity).map(|part| part.0),
            Some([7.0; 3])
        );
    }
}
