use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use std::sync::{Arc, Mutex};
use parking_lot::Mutex as ParkingLotMutex;
use crossbeam::queue::{ArrayQueue, SegQueue};

// Compare standard Mutex vs parking_lot Mutex
fn bench_mutex_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("mutex_comparison");

    group.bench_function("std_mutex_single_thread", |b| {
        let counter = Arc::new(Mutex::new(0));
        b.iter(|| {
            let mut guard = counter.lock().unwrap();
            *guard += 1;
            black_box(*guard)
        });
    });

    group.bench_function("parking_lot_mutex_single_thread", |b| {
        let counter = Arc::new(ParkingLotMutex::new(0));
        b.iter(|| {
            let mut guard = counter.lock();
            *guard += 1;
            black_box(*guard)
        });
    });

    group.finish();
}

// Benchmark lock-free queue operations
fn bench_lockfree_queue(c: &mut Criterion) {
    let mut group = c.benchmark_group("lockfree_queue");

    group.bench_function("segqueue_push_pop", |b| {
        let queue = SegQueue::new();
        b.iter(|| {
            queue.push(black_box(42));
            queue.pop()
        });
    });

    group.bench_function("arrayqueue_push_pop", |b| {
        let queue = ArrayQueue::new(1000);
        b.iter(|| {
            let _ = queue.push(black_box(42));
            queue.pop()
        });
    });

    group.finish();
}

// Benchmark batch operations with lock-free structures
fn bench_batch_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("batch_operations");

    for size in [10, 100, 1_000].iter() {
        group.bench_with_input(
            BenchmarkId::new("segqueue_batch_push", size),
            size,
            |b, &size| {
                b.iter(|| {
                    let queue = SegQueue::new();
                    for i in 0..size {
                        queue.push(black_box(i));
                    }
                    queue
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("arrayqueue_batch_push", size),
            size,
            |b, &size| {
                b.iter(|| {
                    let queue = ArrayQueue::new(size);
                    for i in 0..size {
                        let _ = queue.push(black_box(i));
                    }
                    queue
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("vec_with_mutex", size),
            size,
            |b, &size| {
                b.iter(|| {
                    let vec = Arc::new(Mutex::new(Vec::new()));
                    for i in 0..size {
                        vec.lock().unwrap().push(black_box(i));
                    }
                    vec
                });
            },
        );
    }

    group.finish();
}

// Benchmark contention scenarios
fn bench_contention(c: &mut Criterion) {
    let mut group = c.benchmark_group("contention_scenarios");

    group.bench_function("mutex_high_contention", |b| {
        let counter = Arc::new(Mutex::new(0));
        b.iter(|| {
            for _ in 0..100 {
                let mut guard = counter.lock().unwrap();
                *guard += 1;
            }
        });
    });

    group.bench_function("parking_lot_high_contention", |b| {
        let counter = Arc::new(ParkingLotMutex::new(0));
        b.iter(|| {
            for _ in 0..100 {
                let mut guard = counter.lock();
                *guard += 1;
            }
        });
    });

    group.finish();
}

// Benchmark queue throughput
fn bench_queue_throughput(c: &mut Criterion) {
    let mut group = c.benchmark_group("queue_throughput");

    group.bench_function("segqueue_throughput", |b| {
        let queue = SegQueue::new();
        b.iter(|| {
            for i in 0..1000 {
                queue.push(black_box(i));
            }
            for _ in 0..1000 {
                queue.pop();
            }
        });
    });

    group.bench_function("arrayqueue_throughput", |b| {
        let queue = ArrayQueue::new(1000);
        b.iter(|| {
            for i in 0..1000 {
                let _ = queue.push(black_box(i));
            }
            for _ in 0..1000 {
                queue.pop();
            }
        });
    });

    group.finish();
}

// Benchmark memory ordering operations
fn bench_memory_ordering(c: &mut Criterion) {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let mut group = c.benchmark_group("memory_ordering");

    let counter = Arc::new(AtomicUsize::new(0));

    group.bench_function("atomic_relaxed", |b| {
        b.iter(|| {
            counter.fetch_add(1, Ordering::Relaxed);
        });
    });

    group.bench_function("atomic_acquire_release", |b| {
        b.iter(|| {
            counter.fetch_add(1, Ordering::AcqRel);
        });
    });

    group.bench_function("atomic_seqcst", |b| {
        b.iter(|| {
            counter.fetch_add(1, Ordering::SeqCst);
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_mutex_comparison,
    bench_lockfree_queue,
    bench_batch_operations,
    bench_contention,
    bench_queue_throughput,
    bench_memory_ordering
);
criterion_main!(benches);
