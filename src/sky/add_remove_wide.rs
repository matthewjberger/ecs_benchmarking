use sky_ecs::{EntityId, World};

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

pub struct Benchmark(World, Vec<EntityId>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut world = World::new();
        let entities = (0..10_000)
            .map(|_| {
                let entity = world.spawn((
                    Part0([1.0; 3]),
                    Part1([1.0; 3]),
                    Part2([1.0; 3]),
                    Part3([1.0; 3]),
                    Part4([1.0; 3]),
                    Part5([1.0; 3]),
                    Part6([1.0; 3]),
                    Part7([1.0; 3]),
                ));
                world.insert(entity, Part8([1.0; 3]));
                world.insert(entity, Part9([1.0; 3]));
                world.insert(entity, Part10([1.0; 3]));
                world.insert(entity, Part11([1.0; 3]));
                world.insert(entity, Part12([1.0; 3]));
                world.insert(entity, Part13([1.0; 3]));
                world.insert(entity, Part14([1.0; 3]));
                world.insert(entity, Part15([1.0; 3]));
                entity
            })
            .collect();

        Self(world, entities)
    }

    pub fn run(&mut self) {
        for &entity in &self.1 {
            self.0.insert(entity, Extra([0.0; 3]));
        }

        for &entity in &self.1 {
            self.0.remove::<Extra>(entity);
        }
    }
}
