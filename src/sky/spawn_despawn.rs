use cgmath::*;
use sky_ecs::{EntityId, World};

#[derive(Clone, Copy)]
struct Transform(Matrix4<f32>);

#[derive(Clone, Copy)]
struct Position(Vector3<f32>);

#[derive(Clone, Copy)]
struct Rotation(Vector3<f32>);

#[derive(Clone, Copy)]
struct Velocity(Vector3<f32>);

pub struct Benchmark(World, Vec<EntityId>, usize);

impl Benchmark {
    pub fn setup() -> Self {
        Self::sized(10_000)
    }

    pub fn sized(count: usize) -> Self {
        let mut bench = Self(World::new(), Vec::with_capacity(count), count);
        bench.run();
        bench
    }

    pub fn run(&mut self) {
        self.1.clear();
        for _ in 0..self.2 {
            self.1.push(self.0.spawn((
                Transform(Matrix4::from_scale(1.0)),
                Position(Vector3::unit_x()),
                Rotation(Vector3::unit_x()),
                Velocity(Vector3::unit_x()),
            )));
        }

        for &entity in &self.1 {
            self.0.despawn(entity);
        }
    }
}
