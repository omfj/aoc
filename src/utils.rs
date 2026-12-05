pub trait CountDigits {
    /// Count the number of digits in the number.
    fn digits(&self) -> u64;
}

// TODO: maybe create a macro for generating this for all u* types
impl CountDigits for u64 {
    fn digits(&self) -> u64 {
        if *self == 0 {
            return 1;
        }
        let mut count = 0;
        let mut n = *self;
        while n > 0 {
            count += 1;
            n /= 10;
        }
        count
    }
}
