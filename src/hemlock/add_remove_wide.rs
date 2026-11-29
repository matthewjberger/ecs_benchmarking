use hemlock_ecs::entity::Entity;
use hemlock_ecs::storage::{Storage, attach, forget_removals, remove, set, spawn_with};
use hemlock_ecs::system::System;

macro_rules! parts {
    ($($name:ident),+) => {
        $(
            #[derive(Clone, Copy)]
            struct $name([f32; 3]);
        )+
    };
}

parts!(
    Part0, Part1, Part2, Part3, Part4, Part5, Part6, Part7, Part8, Part9, Part10, Part11, Part12,
    Part13, Part14, Part15, Extra
);

pub struct Benchmark(Storage, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut storage = Storage::default();
        let entities = (0..10_000)
            .map(|_| {
                let entity = spawn_with(
                    &mut storage,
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
                );
                attach(
                    &mut storage,
                    entity,
                    (
                        Part8([1.0; 3]),
                        Part9([1.0; 3]),
                        Part10([1.0; 3]),
                        Part11([1.0; 3]),
                        Part12([1.0; 3]),
                        Part13([1.0; 3]),
                        Part14([1.0; 3]),
                        Part15([1.0; 3]),
                    ),
                );
                entity
            })
            .collect();

        Self(storage, entities)
    }

    pub fn run(&mut self) {
        for &entity in &self.1 {
            set(&mut self.0, entity, Extra([0.0; 3]));
        }

        for &entity in &self.1 {
            remove::<Extra>(&mut self.0, entity);
        }

        forget_removals(&mut self.0, std::iter::empty::<&System>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hemlock_ecs::storage::{get, query};

    #[test]
    fn a_row_move_keeps_all_sixteen_components() {
        let mut bench = Benchmark::setup();
        let Some(&entity) = bench.1.get(4_321) else {
            panic!("the benchmark holds 10,000 entities");
        };
        set(&mut bench.0, entity, Part0([5.0; 3]));
        set(&mut bench.0, entity, Part15([9.0; 3]));

        for &each in &bench.1 {
            set(&mut bench.0, each, Extra([0.0; 3]));
        }
        assert_eq!(query::<&Extra>(&bench.0).count(), 10_000);
        assert_eq!(
            get::<Part0>(&bench.0, entity).map(|part| part.0),
            Some([5.0; 3])
        );
        assert_eq!(
            get::<Part15>(&bench.0, entity).map(|part| part.0),
            Some([9.0; 3])
        );

        for &each in &bench.1 {
            remove::<Extra>(&mut bench.0, each);
        }
        assert_eq!(query::<&Extra>(&bench.0).count(), 0);
        assert_eq!(query::<&Part8>(&bench.0).count(), 10_000);
        assert_eq!(
            get::<Part0>(&bench.0, entity).map(|part| part.0),
            Some([5.0; 3])
        );
        assert_eq!(
            get::<Part15>(&bench.0, entity).map(|part| part.0),
            Some([9.0; 3])
        );
    }
}
