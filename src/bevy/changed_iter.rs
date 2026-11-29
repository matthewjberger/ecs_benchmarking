use bevy_ecs::prelude::*;
use cgmath::*;

#[derive(Component, Clone, Copy)]
struct Position(Vector3<f32>);

#[derive(Component, Clone, Copy)]
struct Velocity(Vector3<f32>);

#[derive(Resource, Default)]
struct Gathered {
    moved: Vec<Entity>,
}

pub const ENTITY_COUNT: usize = 10_000;
pub const MOVING_EVERY: usize = 10;

fn integrate(mut bodies: Query<(&mut Position, &Velocity)>) {
    for (mut position, velocity) in &mut bodies {
        if velocity.0.x != 0.0 {
            position.0 += velocity.0;
        }
    }
}

fn gather(changed: Query<Entity, Changed<Position>>, mut gathered: ResMut<Gathered>) {
    gathered.moved.clear();
    gathered.moved.extend(changed.iter());
}

pub struct Benchmark(World, Schedule);

impl Benchmark {
    pub fn setup() -> Self {
        let mut world = World::new();
        world.spawn_batch((0..ENTITY_COUNT).map(|index| {
            let speed = match index % MOVING_EVERY {
                0 => 1.0,
                _ => 0.0,
            };
            (
                Position(Vector3::unit_x()),
                Velocity(Vector3::new(speed, 0.0, 0.0)),
            )
        }));
        world.insert_resource(Gathered::default());

        let mut schedule = Schedule::default();
        schedule.add_systems((integrate, gather).chain());

        let mut bench = Self(world, schedule);
        bench.run();
        bench.run();
        bench
    }

    pub fn run(&mut self) {
        self.1.run(&mut self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gathers_only_the_rows_that_moved() {
        let mut bench = Benchmark::setup();

        bench.run();

        let gathered = bench.0.resource::<Gathered>();
        assert_eq!(gathered.moved.len(), ENTITY_COUNT / MOVING_EVERY);
        let mut positions = bench.0.query::<&Position>();
        let farthest = positions
            .iter(&bench.0)
            .map(|position| position.0.x)
            .fold(0.0, f32::max);
        assert!((farthest - 4.0).abs() < 1e-3);
    }
}
