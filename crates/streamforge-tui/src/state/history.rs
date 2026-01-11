/// A fixed-size circular buffer
/// Optimized to avoid allocations after initialization
#[derive(Clone)]
pub struct RingBuffer<T, const N: usize> {
    buffer: [T; N],
    head: usize,
    count: usize,
}

impl<T: Copy + Clone, const N: usize> RingBuffer<T, N> {
    /// Creates a new ring buffer filled with a default value
    pub fn new(default: T) -> Self {
        Self {
            buffer: [default; N],
            head: 0,
            count: 0,
        }
    }

    /// Pushes a new value, overwriting the oldest if the buffer is full
    pub fn push(&mut self, value: T) {
        self.buffer[self.head] = value;
        self.head = (self.head + 1) % N;

        if self.count < N {
            self.count += 1;
        }
    }

    /// Returns the latest `n` values in chronological order (oldest → newest)
    pub fn latest(&self, n: usize) -> Vec<T> {
        let len = self.count.min(n);
        if len == 0 {
            return Vec::new();
        }

        let mut result = Vec::with_capacity(len);

        // Collect newest → oldest
        for i in 0..len {
            let index = (self.head as isize - i as isize - 1).rem_euclid(N as isize) as usize;
            result.push(self.buffer[index]);
        }

        // Reverse to chronological order
        result.reverse();
        result
    }

    /// Returns true if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Returns the number of stored elements
    pub fn len(&self) -> usize {
        self.count
    }
}
