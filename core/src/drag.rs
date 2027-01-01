//! Where a row that is dragged goes, in a list whose rows have one height. In the Android app: Place.java.

/// The place of row `from`, out of `count`, after it was dragged `by` rows.
pub fn place(from: usize, count: usize, by: f64) -> usize {
    (from as f64 + by).round().clamp(0.0, count.saturating_sub(1) as f64) as usize
}

/// How many rows row `i` moves, to make room for row `from` at the place `to`.
pub fn shift(from: usize, to: usize, i: usize) -> f64 {
    if i == from { to as f64 - from as f64 } else if from < i && i <= to { -1.0 } else if to <= i && i < from { 1.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places() {
        assert_eq!([0.0, 0.4, 0.6, 2.2, 99.0].map(|by| place(0, 4, by)), [0, 0, 1, 2, 3]);
        assert_eq!([-0.4, -0.6, -99.0].map(|by| place(3, 4, by)), [3, 2, 0]);
        assert_eq!(place(0, 1, 5.0), 0);
        // whatever goes where, each row has its own place
        for from in 0..5 {
            for to in 0..5 {
                let mut order: Vec<usize> = (0..5).collect();
                let l = order.remove(from);
                order.insert(to, l);
                assert_eq!(order.iter().map(|i| *i as f64 + shift(from, to, *i)).collect::<Vec<_>>(), [0.0, 1.0, 2.0, 3.0, 4.0]);
            }
        }
    }
}
