use bevy_ecs::prelude::*;

macro_rules! parts {
    ($($name:ident),+) => {
        $(
            #[derive(Component, Clone, Copy)]
            struct $name([f32; 3]);
        )+
    };
}

parts!(
    Part0, Part1, Part2, Part3, Part4, Part5, Part6, Part7, Part8, Part9, Part10, Part11, Part12,
    Part13, Part14, Part15, Extra
);

pub struct Benchmark(World, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut world = World::new();
        let entities = (0..10_000)
            .map(|_| {
                world
                    .spawn((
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
                    ))
                    .id()
            })
            .collect();

        Self(world, entities)
    }

    pub fn run(&mut self) {
        for entity in &self.1 {
            self.0.entity_mut(*entity).insert(Extra([0.0; 3]));
        }

        for entity in &self.1 {
            self.0.entity_mut(*entity).remove::<Extra>();
        }
    }
}
