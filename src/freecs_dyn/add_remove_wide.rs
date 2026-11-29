use freecs::Entity;
use freecs::dynamic::DynWorld;

macro_rules! parts {
    ($($name:ident),+) => {
        $(
            #[derive(Clone, Copy, Default)]
            struct $name([f32; 3]);
        )+
        freecs::impl_component!($($name),+);
    };
}

parts!(
    Part0, Part1, Part2, Part3, Part4, Part5, Part6, Part7, Part8, Part9, Part10, Part11, Part12,
    Part13, Part14, Part15, Extra
);

pub struct Benchmark(DynWorld, Vec<Entity>);

impl Benchmark {
    pub fn setup() -> Self {
        let mut world = DynWorld::new();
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
                world.set(entity, Part8([1.0; 3]));
                world.set(entity, Part9([1.0; 3]));
                world.set(entity, Part10([1.0; 3]));
                world.set(entity, Part11([1.0; 3]));
                world.set(entity, Part12([1.0; 3]));
                world.set(entity, Part13([1.0; 3]));
                world.set(entity, Part14([1.0; 3]));
                world.set(entity, Part15([1.0; 3]));
                entity
            })
            .collect();

        Self(world, entities)
    }

    pub fn run(&mut self) {
        for &entity in &self.1 {
            self.0.set(entity, Extra([0.0; 3]));
        }

        for &entity in &self.1 {
            self.0.remove::<Extra>(entity);
        }
    }
}
