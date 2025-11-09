// Rust core library for benchmarking
// This library provides core data structures and algorithms for performance testing

/// Simple vector transformation function
pub fn transform_vector(input: Vec<i32>) -> Vec<i32> {
    input.iter().map(|x| x * 2).collect()
}

/// Memory allocation test function
pub fn allocate_and_process(size: usize) -> Vec<u64> {
    let mut vec = Vec::with_capacity(size);
    for i in 0..size {
        vec.push(i as u64);
    }
    vec
}

/// Simple orderbook structure for benchmarking
#[derive(Clone, Debug)]
pub struct Order {
    pub price: f64,
    pub quantity: u64,
    pub timestamp: u64,
}

impl Order {
    pub fn new(price: f64, quantity: u64, timestamp: u64) -> Self {
        Self { price, quantity, timestamp }
    }
}

#[derive(Default)]
pub struct OrderBook {
    pub bids: Vec<Order>,
    pub asks: Vec<Order>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_bid(&mut self, order: Order) {
        self.bids.push(order);
        self.bids.sort_by(|a, b| b.price.partial_cmp(&a.price).unwrap());
    }

    pub fn add_ask(&mut self, order: Order) {
        self.asks.push(order);
        self.asks.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());
    }

    pub fn best_bid(&self) -> Option<&Order> {
        self.bids.first()
    }

    pub fn best_ask(&self) -> Option<&Order> {
        self.asks.first()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_vector() {
        let input = vec![1, 2, 3, 4, 5];
        let output = transform_vector(input);
        assert_eq!(output, vec![2, 4, 6, 8, 10]);
    }

    #[test]
    fn test_orderbook() {
        let mut book = OrderBook::new();
        book.add_bid(Order::new(100.0, 10, 1));
        book.add_bid(Order::new(101.0, 5, 2));

        assert_eq!(book.best_bid().unwrap().price, 101.0);
    }
}
