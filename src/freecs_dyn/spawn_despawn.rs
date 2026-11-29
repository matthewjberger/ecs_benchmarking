use cgmath::*;
use freecs::Entity;
use freecs::dynamic::DynWorld;

#[derive(Clone, Copy)]
struct Transform(Matrix4<f32>);
impl Default for Transform {
    fn default() -> Self {
        Self(Matrix4::identity())
    }
}

#[derive(Clone, Copy)]
struct Position(Vector3<f32>);
impl Default for Position {
    fn default() -> Self {
        Self(Vector3::new(0.0, 0.0, 0.0))
    }
}

#[derive(Clone, Copy)]
struct Rotation(Vector3<f32>);
impl Default for Rotation {
    fn default() -> Self {
        Self(Vector3::new(0.0, 0.0, 0.0))
    }
}

#[derive(Clone, Copy)]
struct Velocity(Vector3<f32>);
impl Default for Velocity {
    fn default() -> Self {
        Self(Vector3::new(0.0, 0.0, 0.0))
    }
}

freecs::impl_component!(Transform, Position, Rotation, Velocity);

pub struct Benchmark(DynWorld, Vec<Entity>, usize);

impl Benchmark {
    pub fn setup() -> Self {
        Self::sized(10_000)
    }

    pub fn sized(count: usize) -> Self {
        let mut bench = Self(DynWorld::new(), Vec::with_capacity(count), count);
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

        self.0.despawn_entities(&self.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_then_despawns_every_entity() {
        let mut bench = Benchmark::setup();
        assert_eq!(bench.0.entity_count(), 0);

        bench.run();

        assert_eq!(bench.1.len(), 10_000);
        assert_eq!(bench.0.entity_count(), 0);
    }
}
