use serde::Serialize;

/// Duration statistics in nanoseconds, with the quantile convention recorded.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub samples: usize,
    pub median_ns: u64,
    pub p95_ns: u64,
    pub min_ns: u64,
    pub max_ns: u64,
    pub iqr_ns: u64,
    pub quantile_method: &'static str,
}

/// Summarize durations using nearest-rank p95 and quartiles.
///
/// An even-sized median uses the midpoint rounded down without overflowing.
/// Empty input returns `None`. Callers must exclude warmups and decide whether
/// failed runs are eligible; this function does not filter the supplied samples.
///
/// ```
/// use comb_xtask::statistics::summarize;
///
/// let summary = summarize(&[40, 10, 30, 20]).unwrap();
/// assert_eq!(summary.median_ns, 25);
/// assert_eq!(summary.p95_ns, 40);
/// ```
pub fn summarize(samples: &[u64]) -> Option<Summary> {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let min_ns = *sorted.first()?;
    let max_ns = *sorted.last()?;
    let count = sorted.len();
    let median_ns = if count.is_multiple_of(2) {
        sorted[count / 2 - 1].midpoint(sorted[count / 2])
    } else {
        sorted[count / 2]
    };
    Some(Summary {
        samples: count,
        median_ns,
        p95_ns: sorted[(count * 95).div_ceil(100) - 1],
        min_ns,
        max_ns,
        iqr_ns: sorted[(count * 3).div_ceil(4) - 1] - sorted[count.div_ceil(4) - 1],
        quantile_method: "nearest-rank; even-count median midpoint rounded down",
    })
}

#[cfg(test)]
mod tests {
    use super::summarize;

    #[test]
    fn nearest_rank_does_not_interpolate_p95() {
        let result = summarize(&(1..=15).rev().collect::<Vec<_>>()).unwrap();
        assert_eq!(result.samples, 15);
        assert_eq!(result.median_ns, 8);
        assert_eq!(result.p95_ns, 15);
        assert_eq!(result.iqr_ns, 8);
    }

    #[test]
    fn empty_singleton_and_maximum_samples_are_defined() {
        assert!(summarize(&[]).is_none());
        assert_eq!(summarize(&[42]).unwrap().iqr_ns, 0);
        assert_eq!(
            summarize(&[u64::MAX - 2, u64::MAX]).unwrap().median_ns,
            u64::MAX - 1
        );
    }
}
