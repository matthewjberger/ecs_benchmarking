use freecs::Entity;
use freecs::dynamic::DynWorld;

#[derive(Clone, Copy, Default)]
struct Position([f32; 3]);

#[derive(Clone, Copy, Default)]
struct Velocity([f32; 3]);

freecs::impl_component!(Position, Velocity);

pub struct Benchmark(DynWorld, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut world = DynWorld::new();
        let entities = (0..10_000)
            .map(|_| world.spawn((Position([0.0; 3]), Velocity([1.0; 3]))))
            .collect();

        Self(world, crate::shuffled(entities))
    }

    pub fn run(&mut self) {
        for &entity in &self.1 {
            let Some(velocity) = self.0.get::<Velocity>(entity).copied() else {
                continue;
            };
            if let Some(position) = self.0.get_mut::<Position>(entity) {
                position.0[0] += velocity.0[0];
            }
        }
    }
}
