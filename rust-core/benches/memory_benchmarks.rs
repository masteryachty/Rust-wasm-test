use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use rust_core::{allocate_and_process, transform_vector};

fn bench_vector_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_allocation");

    for size in [100, 1_000, 10_000, 100_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                allocate_and_process(black_box(size))
            });
        });
    }

    group.finish();
}

fn bench_vector_transformation(c: &mut Criterion) {
    let mut group = c.benchmark_group("vector_transformation");

    for size in [100, 1_000, 10_000].iter() {
        let input: Vec<i32> = (0..*size).collect();
        group.bench_with_input(BenchmarkId::from_parameter(size), &input, |b, input| {
            b.iter(|| {
                transform_vector(black_box(input.clone()))
            });
        });
    }

    group.finish();
}

fn bench_memory_reallocation(c: &mut Criterion) {
    c.bench_function("memory_reallocation", |b| {
        b.iter(|| {
            let mut vec = Vec::new();
            for i in 0..1000 {
                vec.push(black_box(i));
            }
            vec
        });
    });
}

fn bench_preallocated_memory(c: &mut Criterion) {
    c.bench_function("preallocated_memory", |b| {
        b.iter(|| {
            let mut vec = Vec::with_capacity(1000);
            for i in 0..1000 {
                vec.push(black_box(i));
            }
            vec
        });
    });
}

criterion_group!(
    benches,
    bench_vector_allocation,
    bench_vector_transformation,
    bench_memory_reallocation,
    bench_preallocated_memory
);
criterion_main!(benches);
