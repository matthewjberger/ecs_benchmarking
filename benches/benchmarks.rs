use criterion::{Criterion, criterion_group, criterion_main};
use ecs_benchmarking::{bevy, freecs_dyn, hemlock, sky};

macro_rules! run_impl {
    ($group:expr, $module:ident, $lib:ident, $label:literal) => {
        $group.bench_function($label, |bencher| {
            let mut bench = $lib::$module::Benchmark::setup();
            bencher.iter(move || bench.run());
        });
    };
}

// To add another ECS library: create `src/<lib>/<scenario>.rs` modules that
// expose `Benchmark::setup()` / `run()`, import the module below, and add one
// `run_impl!` line per library here. The report auto-discovers every column.
macro_rules! scenario {
    ($criterion:expr, $group:literal, $module:ident) => {{
        let mut group = $criterion.benchmark_group($group);
        run_impl!(group, $module, freecs_dyn, "freecs");
        run_impl!(group, $module, bevy, "bevy");
        run_impl!(group, $module, sky, "skyecs");
        run_impl!(group, $module, hemlock, "hemlock");
        group.finish();
    }};
}

// A scenario that only the named libraries have a module for: it measures a
// path that the other libraries have no like-for-like form of in this suite.
macro_rules! partial_scenario {
    ($criterion:expr, $group:literal, $module:ident, [$(($lib:ident, $label:literal)),+]) => {{
        let mut group = $criterion.benchmark_group($group);
        $(run_impl!(group, $module, $lib, $label);)+
        group.finish();
    }};
}

// A scenario that runs an existing module at a larger entity count, with fewer
// samples because one pass takes tens of milliseconds.
macro_rules! large_scenario {
    ($criterion:expr, $group:literal, $module:ident, $count:literal) => {{
        let mut group = $criterion.benchmark_group($group);
        group.sample_size(20);
        large_impl!(group, $module, freecs_dyn, "freecs", $count);
        large_impl!(group, $module, bevy, "bevy", $count);
        large_impl!(group, $module, sky, "skyecs", $count);
        large_impl!(group, $module, hemlock, "hemlock", $count);
        group.finish();
    }};
}

macro_rules! large_impl {
    ($group:expr, $module:ident, $lib:ident, $label:literal, $count:literal) => {
        $group.bench_function($label, |bencher| {
            let mut bench = $lib::$module::Benchmark::sized($count);
            bencher.iter(move || bench.run());
        });
    };
}

fn benches(criterion: &mut Criterion) {
    scenario!(criterion, "simple_insert", simple_insert);
    scenario!(criterion, "simple_iter", simple_iter);
    scenario!(criterion, "fragmented_iter", frag_iter);
    scenario!(criterion, "heavy_compute", heavy_compute);
    scenario!(criterion, "add_remove", add_remove);
    scenario!(criterion, "schedule", schedule);
    scenario!(criterion, "spawn_despawn", spawn_despawn);
    scenario!(criterion, "spawn_despawn_wide", spawn_despawn_wide);
    scenario!(criterion, "add_remove_wide", add_remove_wide);
    scenario!(criterion, "random_access", random_access);
    large_scenario!(criterion, "spawn_despawn_large", spawn_despawn, 1_000_000);
    large_scenario!(criterion, "add_remove_large", add_remove, 1_000_000);
    scenario!(criterion, "wide_iter", wide_iter);
    partial_scenario!(
        criterion,
        "changed_iter",
        changed_iter,
        [(bevy, "bevy"), (hemlock, "hemlock")]
    );
    partial_scenario!(
        criterion,
        "deferred_edits",
        deferred_edits,
        [(hemlock, "hemlock")]
    );
}

criterion_group!(benchmarks, benches);
criterion_main!(benchmarks);
