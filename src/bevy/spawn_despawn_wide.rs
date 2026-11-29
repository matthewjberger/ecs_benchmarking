use bevy_ecs::prelude::*;

macro_rules! parts {
    ($($name:ident),+) => {
        $(
            #[derive(Component, Clone, Copy)]
            struct $name([f32; 3]);
        )+
    };
}

parts!(Part0, Part1, Part2, Part3, Part4, Part5, Part6, Part7);

pub struct Benchmark(World, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut bench = Self(World::new(), Vec::with_capacity(10_000));
        bench.run();
        bench
    }

    pub fn run(&mut self) {
        self.1.clear();
        for _ in 0..10_000 {
            self.1.push(
                self.0
                    .spawn((
                        Part0([1.0; 3]),
                        Part1([1.0; 3]),
                        Part2([1.0; 3]),
                        Part3([1.0; 3]),
                        Part4([1.0; 3]),
                        Part5([1.0; 3]),
                        Part6([1.0; 3]),
                        Part7([1.0; 3]),
                    ))
                    .id(),
            );
        }

        for &entity in &self.1 {
            self.0.despawn(entity);
        }
    }
}
