use bevy_ecs::prelude::*;

#[derive(Component, Clone, Copy)]
struct Position([f32; 3]);

#[derive(Component, Clone, Copy)]
struct Velocity([f32; 3]);

pub struct Benchmark(World, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut world = World::new();
        let entities = (0..10_000)
            .map(|_| world.spawn((Position([0.0; 3]), Velocity([1.0; 3]))).id())
            .collect();

        Self(world, crate::shuffled(entities))
    }

    pub fn run(&mut self) {
        for &entity in &self.1 {
            let Some(velocity) = self.0.get::<Velocity>(entity).copied() else {
                continue;
            };
            if let Some(mut position) = self.0.get_mut::<Position>(entity) {
                position.0[0] += velocity.0[0];
            }
        }
    }
}
