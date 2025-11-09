use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use rust_core::{Order, OrderBook};

fn bench_orderbook_insertion(c: &mut Criterion) {
    let mut group = c.benchmark_group("orderbook_insertion");

    for size in [10, 100, 1_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let mut book = OrderBook::new();
                for i in 0..size {
                    book.add_bid(Order::new(
                        black_box(100.0 + i as f64),
                        black_box(10),
                        black_box(i as u64),
                    ));
                    book.add_ask(Order::new(
                        black_box(101.0 + i as f64),
                        black_box(10),
                        black_box(i as u64),
                    ));
                }
                book
            });
        });
    }

    group.finish();
}

fn bench_orderbook_best_bid_ask(c: &mut Criterion) {
    let mut book = OrderBook::new();
    for i in 0..1000 {
        book.add_bid(Order::new(100.0 + i as f64, 10, i as u64));
        book.add_ask(Order::new(101.0 + i as f64, 10, i as u64));
    }

    c.bench_function("orderbook_best_bid_ask", |b| {
        b.iter(|| {
            let _ = black_box(book.best_bid());
            let _ = black_box(book.best_ask());
        });
    });
}

fn bench_orderbook_batch_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("orderbook_batch_operations");

    for batch_size in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(batch_size),
            batch_size,
            |b, &batch_size| {
                b.iter(|| {
                    let mut book = OrderBook::new();
                    for i in 0..batch_size {
                        book.add_bid(Order::new(
                            black_box(100.0 - i as f64 * 0.1),
                            black_box(10),
                            black_box(i as u64),
                        ));
                    }
                    for i in 0..batch_size {
                        book.add_ask(Order::new(
                            black_box(101.0 + i as f64 * 0.1),
                            black_box(10),
                            black_box(i as u64),
                        ));
                    }
                    book
                });
            },
        );
    }

    group.finish();
}

fn bench_orderbook_sorted_insertion(c: &mut Criterion) {
    c.bench_function("orderbook_sorted_insertion_100", |b| {
        b.iter(|| {
            let mut book = OrderBook::new();
            // Insert in reverse order to test sorting performance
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
}

criterion_group!(
    benches,
    bench_orderbook_insertion,
    bench_orderbook_best_bid_ask,
    bench_orderbook_batch_operations,
    bench_orderbook_sorted_insertion
);
criterion_main!(benches);
