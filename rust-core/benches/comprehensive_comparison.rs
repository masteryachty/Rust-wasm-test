use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use rust_core::{allocate_and_process, transform_vector, Order, OrderBook};

// Compare different vector operations
fn bench_vector_operations_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("vector_operations_comparison");
    let input: Vec<i32> = (0..10_000).collect();

    group.bench_function("map_double", |b| {
        b.iter(|| {
            let result: Vec<i32> = input.iter().map(|x| black_box(x * 2)).collect();
            result
        });
    });

    group.bench_function("map_square", |b| {
        b.iter(|| {
            let result: Vec<i32> = input.iter().map(|x| black_box(x * x)).collect();
            result
        });
    });

    group.bench_function("filter_even", |b| {
        b.iter(|| {
            let result: Vec<i32> = input
                .iter()
                .filter(|x| black_box(*x % 2 == 0))
                .copied()
                .collect();
            result
        });
    });

    group.bench_function("filter_map_combo", |b| {
        b.iter(|| {
            let result: Vec<i32> = input
                .iter()
                .filter(|x| black_box(*x % 2 == 0))
                .map(|x| black_box(x * 2))
                .collect();
            result
        });
    });

    group.finish();
}

// Compare allocation strategies
fn bench_allocation_strategies(c: &mut Criterion) {
    let mut group = c.benchmark_group("allocation_strategies");

    group.bench_function("vec_with_capacity", |b| {
        b.iter(|| {
            let mut vec = Vec::with_capacity(1000);
            for i in 0..1000 {
                vec.push(black_box(i));
            }
            vec
        });
    });

    group.bench_function("vec_no_capacity", |b| {
        b.iter(|| {
            let mut vec = Vec::new();
            for i in 0..1000 {
                vec.push(black_box(i));
            }
            vec
        });
    });

    group.bench_function("collect_from_iter", |b| {
        b.iter(|| {
            let vec: Vec<u64> = (0..1000).map(|i| black_box(i)).collect();
            vec
        });
    });

    group.finish();
}

// Compare orderbook implementations
fn bench_orderbook_implementations(c: &mut Criterion) {
    let mut group = c.benchmark_group("orderbook_implementations");

    group.bench_function("sequential_insertion", |b| {
        b.iter(|| {
            let mut book = OrderBook::new();
            for i in 0..100 {
                book.add_bid(Order::new(
                    black_box(100.0 + i as f64),
                    black_box(10),
                    black_box(i as u64),
                ));
            }
            book
        });
    });

    group.bench_function("reverse_insertion", |b| {
        b.iter(|| {
            let mut book = OrderBook::new();
            for i in (0..100).rev() {
                book.add_bid(Order::new(
                    black_box(100.0 + i as f64),
                    black_box(10),
                    black_box(i as u64),
                ));
            }
            book
        });
    });

    group.bench_function("random_like_insertion", |b| {
        b.iter(|| {
            let mut book = OrderBook::new();
            for i in 0..100 {
                let price = 100.0 + ((i * 17) % 100) as f64; // Pseudo-random pattern
                book.add_bid(Order::new(black_box(price), black_box(10), black_box(i as u64)));
            }
            book
        });
    });

    group.finish();
}

// Comprehensive data structure comparison
fn bench_data_structure_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("data_structure_comparison");

    // Vec vs array operations
    group.bench_function("vec_iteration", |b| {
        let vec: Vec<i32> = (0..1000).collect();
        b.iter(|| {
            let sum: i32 = vec.iter().map(|x| black_box(*x)).sum();
            sum
        });
    });

    group.bench_function("vec_binary_search", |b| {
        let vec: Vec<i32> = (0..1000).collect();
        b.iter(|| {
            let result = vec.binary_search(&black_box(500));
            result
        });
    });

    group.finish();
}

// Memory-intensive operations comparison
fn bench_memory_intensive_ops(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_intensive_operations");

    for size in [1_000, 10_000, 100_000].iter() {
        group.bench_with_input(BenchmarkId::new("allocate_process", size), size, |b, &size| {
            b.iter(|| allocate_and_process(black_box(size)));
        });

        group.bench_with_input(BenchmarkId::new("clone_vector", size), size, |b, &size| {
            let vec: Vec<i32> = (0..size as i32).collect();
            b.iter(|| vec.clone());
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_vector_operations_comparison,
    bench_allocation_strategies,
    bench_orderbook_implementations,
    bench_data_structure_comparison,
    bench_memory_intensive_ops
);
criterion_main!(benches);
