//! SOURCE
//! <https://users.rust-lang.org/t/assert-eq-giving-weird-results-with-f32-f64-on-macos/137405/17>

use std::{cmp::Ordering, fmt::Debug};

// --------------------------------------------------------------------------
// Utility functions
// --------------------------------------------------------------------------

#[cfg(test)]
fn assert_arrays_equal<T: FloatType>(array_a: &[FloatOrd<T>], array_b: &[T]) {
    assert_eq!(array_a.len(), array_b.len());
    for (a, b) in array_a
        .iter()
        .map(|val| val.into_inner())
        .zip(array_b.iter().copied())
    {
        /*if !(a == b) {
            println!("{:.16} != {:.16}", a, b);
            println!("{:08X} != {:08X}", a.to_bits(), b.to_bits());
            panic!("Did *not* match!");
        }*/
        assert_eq!(a, b);
    }
}

// --------------------------------------------------------------------------
// Generic float type
// --------------------------------------------------------------------------

pub trait FloatType: Copy + Clone + PartialEq + PartialOrd + Default + Debug {
    fn is_nan(self) -> bool;
}

impl FloatType for f32 {
    #[inline]
    fn is_nan(self) -> bool {
        f32::is_nan(self)
    }
}

impl FloatType for f64 {
    #[inline]
    fn is_nan(self) -> bool {
        f64::is_nan(self)
    }
}

// --------------------------------------------------------------------------
// Ordered wrapper
// --------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct FloatOrd<T: FloatType>(T);

impl<T: FloatType> FloatOrd<T> {
    #[inline]
    #[allow(clippy::result_unit_err)]
    pub fn new(value: T) -> Result<Self, ()> {
        if value.is_nan() {
            return Err(());
        }
        Ok(Self(value))
    }

    #[inline]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T: FloatType> PartialEq for FloatOrd<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: FloatType> Eq for FloatOrd<T> {}

impl<T: FloatType> PartialOrd for FloatOrd<T> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: FloatType> Ord for FloatOrd<T> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        if self.0 < other.0 {
            Ordering::Less
        } else if self.0 > other.0 {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn test_float_1a() {
    static VALUES: [f32; 11usize] = [
        f32::NEG_INFINITY,
        f32::MIN,
        -16777215.0f32,
        -1.0f32,
        -f32::MIN_POSITIVE,
        0.0f32,
        f32::MIN_POSITIVE,
        1.0f32,
        16777215.0f32,
        f32::MAX,
        f32::INFINITY,
    ];

    let ordered: Vec<FloatOrd<f32>> = VALUES
        .iter()
        .copied()
        .map(|val| FloatOrd::new(val).unwrap())
        .collect();
    let n = ordered.len();
    for i in 0..999999999usize {
        let mut array = ordered.clone();
        array.rotate_left(i % n);
        array.sort();
        assert_arrays_equal(&array[..], &VALUES[..]);
    }
}

#[test]
fn test_float_1b() {
    static VALUES: [f64; 11usize] = [
        f64::NEG_INFINITY,
        f64::MIN,
        -9007199254740991.0f64,
        -1.0f64,
        -f64::MIN_POSITIVE,
        0.0f64,
        f64::MIN_POSITIVE,
        1.0f64,
        9007199254740991.0f64,
        f64::MAX,
        f64::INFINITY,
    ];

    let ordered: Vec<FloatOrd<f64>> = VALUES
        .iter()
        .copied()
        .map(|val| FloatOrd::new(val).unwrap())
        .collect();
    let n = ordered.len();
    for i in 0..999999999usize {
        let mut array = ordered.clone();
        array.rotate_left(i % n);
        array.sort();
        assert_arrays_equal(&array[..], &VALUES[..]);
    }
}

#[test]
fn test_float_2a() {
    static VALUES: [f32; 11usize] = [
        f32::MIN,
        -16777215.0f32,
        -1.0f32,
        -f32::EPSILON,
        -f32::MIN_POSITIVE / 2.0f32,
        0.0f32,
        f32::MIN_POSITIVE / 2.0f32,
        f32::EPSILON,
        1.0f32,
        16777215.0f32,
        f32::MAX,
    ];

    let ordered: Vec<FloatOrd<f32>> = VALUES
        .iter()
        .copied()
        .map(|val| FloatOrd::new(val).unwrap())
        .collect();
    let n = ordered.len();
    for i in 0..999999999usize {
        let mut array = ordered.clone();
        array.rotate_left(i % n);
        array.sort();
        assert_arrays_equal(&array[..], &VALUES[..]);
    }
}

#[test]
fn test_float_2b() {
    static VALUES: [f64; 11usize] = [
        f64::MIN,
        -9007199254740991.0f64,
        -1.0f64,
        -f64::EPSILON,
        -f64::MIN_POSITIVE / 2.0f64,
        0.0f64,
        f64::MIN_POSITIVE / 2.0f64,
        f64::EPSILON,
        1.0f64,
        9007199254740991.0f64,
        f64::MAX,
    ];

    let ordered: Vec<FloatOrd<f64>> = VALUES
        .iter()
        .copied()
        .map(|val| FloatOrd::new(val).unwrap())
        .collect();
    let n = ordered.len();
    for i in 0..999999999usize {
        let mut array = ordered.clone();
        array.rotate_left(i % n);
        array.sort();
        assert_arrays_equal(&array[..], &VALUES[..]);
    }
}
