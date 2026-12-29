//! Percentiles that say how sure they are.
//!
//! "The p99 is 259 ms." With 300 requests, that number depends on the three slowest ones. This
//! crate gives the percentile with the limits between which the real one is:
//!
//! ```
//! use percentile::Percentile;
//! # use std::time::Duration;
//! # let mut latencies: Vec<_> = (1..=1000).map(Duration::from_millis).collect();
//!
//! let p99 = Percentile::new(0.99).of(&mut latencies)?;
//!
//! assert_eq!(p99.to_string(), "990ms (983ms to 997ms, 95% confidence, 1000 samples)");
//! # Ok::<(), percentile::Error>(())
//! ```
//!
//! With too few samples there is no limit on one side, and it says so. To know how many you
//! need:
//!
//! ```
//! # use percentile::Percentile;
//! assert_eq!(Percentile::new(0.99).samples_needed()?, 368);
//! # Ok::<(), percentile::Error>(())
//! ```
//!
//! # Method
//!
//! The limits are two of the samples. However the values are distributed, the number of
//! samples below the real percentile follows a binomial distribution, so it is possible to
//! know between which positions it is. The method is described in W. J. Conover, "Practical
//! Nonparametric Statistics", 3rd edition, 1999, section 3.2, and in H. A. David and H. N.
//! Nagaraja, "Order Statistics", 3rd edition, 2003, section 7.1. The binomial distribution is
//! calculated exactly, not with an approximation.
//!
//! On each side, the probability of being wrong is at most half of what the confidence leaves.
//! So if you only care about the upper limit, a confidence of 0.90 gives one that is right 95 %
//! of the times.
//!
//! The estimate is also one of the samples: the first one that has at least that fraction of
//! them up to it. It is definition 1 of R. J. Hyndman and Y. Fan, "Sample quantiles in
//! statistical packages", The American Statistician 50(4), 1996,
//! <https://doi.org/10.1080/00031305.1996.10473566>. Other programs interpolate between two
//! samples, so they can give something slightly different.
//!
//! # Independent samples
//!
//! All this is for samples that do not depend on each other. If a pause delays ten requests in
//! a row, they count as one, and the limits are too narrow.

mod binomial;

use std::cmp::Ordering;
use std::fmt;

/// Which percentile to estimate, and with how much confidence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percentile {
    fraction: f64,
    confidence: f64,
}

impl Percentile {
    /// A percentile as a fraction: 0.99 is the p99, and 0.5 the median. The confidence of its
    /// limits is 0.95.
    #[must_use]
    pub const fn new(fraction: f64) -> Self {
        Self {
            fraction,
            confidence: 0.95,
        }
    }

    /// The probability that the real percentile is between the limits, at least.
    #[must_use]
    pub const fn confidence(self, confidence: f64) -> Self {
        Self { confidence, ..self }
    }

    /// Estimates it from some samples, which end up in another order.
    ///
    /// They can be numbers, `Duration` or anything that can be compared. It does not sort them
    /// all, which would take longer.
    ///
    /// # Errors
    ///
    /// If there are no samples, one is `NaN`, or the percentile or the confidence are not
    /// between 0 and 1.
    pub fn of<T: PartialOrd + Clone>(&self, samples: &mut [T]) -> Result<Estimate<T>, Error> {
        let ranks = self.ranks(samples.len() as u64)?;
        if samples
            .iter()
            .any(|sample| sample.partial_cmp(sample).is_none())
        {
            return Err(Error::NotComparable);
        }
        // They are at most the number of samples.
        #[allow(clippy::cast_possible_truncation)]
        let index = |rank: u64| rank as usize - 1;
        let order = |a: &T, b: &T| a.partial_cmp(b).unwrap_or(Ordering::Equal);

        let middle = index(ranks.value);
        let (before, value, after) = samples.select_nth_unstable_by(middle, order);
        let value = value.clone();
        let low = ranks.low.map(|rank| match index(rank) {
            low if low < middle => before.select_nth_unstable_by(low, order).1.clone(),
            _ => value.clone(),
        });
        let high = ranks.high.map(|rank| match index(rank) {
            high if high > middle => after
                .select_nth_unstable_by(high - middle - 1, order)
                .1
                .clone(),
            _ => value.clone(),
        });
        let (samples, confidence) = (samples.len(), self.confidence);
        Ok(Estimate {
            low,
            value,
            high,
            samples,
            confidence,
        })
    }

    /// The positions of the estimate and its limits among so many samples, from lowest to
    /// highest. It is for when you have a histogram, or data that are already sorted.
    ///
    /// ```
    /// use percentile::Percentile;
    ///
    /// let ranks = Percentile::new(0.99).ranks(1000)?;
    /// assert_eq!((ranks.low, ranks.value, ranks.high), (Some(983), 990, Some(997)));
    /// # Ok::<(), percentile::Error>(())
    /// ```
    ///
    /// The time grows with the square root of the number of samples: a trillion take some
    /// milliseconds.
    ///
    /// # Errors
    ///
    /// If there are no samples, or the percentile or the confidence are not between 0 and 1.
    pub fn ranks(&self, samples: u64) -> Result<Ranks, Error> {
        let tail = self.tail()?;
        if samples == 0 {
            return Err(Error::Empty);
        }
        let low = binomial::lowest(samples, self.fraction, 1.0 - self.fraction, tail);
        let high = binomial::lowest(samples, 1.0 - self.fraction, self.fraction, tail);
        Ok(Ranks {
            low: (low > 0).then_some(low),
            value: self.nearest_rank(samples),
            high: (high > 0).then(|| samples + 1 - high),
        })
    }

    /// The fewest samples that give both limits. With more, they get closer.
    ///
    /// # Errors
    ///
    /// If the percentile or the confidence are not between 0 and 1.
    pub fn samples_needed(&self) -> Result<u64, Error> {
        let tail = self.tail()?;
        // The upper limit needs that not all of the samples are likely to be below the
        // percentile, and the lower one, that not all of them are likely to be above.
        let common = if self.fraction < 0.5 {
            (-self.fraction).ln_1p()
        } else {
            self.fraction.ln()
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let samples = (tail.ln() / common).ceil() as u64;
        Ok(samples)
    }

    /// The probability of being wrong on each side.
    fn tail(&self) -> Result<f64, Error> {
        if !(self.fraction > 0.0 && self.fraction < 1.0) {
            return Err(Error::Fraction(self.fraction));
        }
        if !(self.confidence > 0.0 && self.confidence < 1.0) {
            return Err(Error::Confidence(self.confidence));
        }
        Ok((1.0 - self.confidence) / 2.0)
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    fn nearest_rank(&self, samples: u64) -> u64 {
        let rank = self.fraction * samples as f64;
        // 0.07 * 100 is a bit more than 7, but it is only due to rounding.
        let rank = if rank - rank.floor() <= 2.0 * f64::EPSILON * rank {
            rank.floor()
        } else {
            rank.ceil()
        };
        (rank as u64).clamp(1, samples)
    }
}

/// A percentile and its limits.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Estimate<T> {
    /// The lower limit. `None` if there are too few samples to know it.
    pub low: Option<T>,
    /// The estimate.
    pub value: T,
    /// The upper limit. `None` if there are too few samples to know it.
    pub high: Option<T>,
    /// How many samples there were.
    pub samples: usize,
    /// The probability that the real percentile is between the limits, at least.
    pub confidence: f64,
}

/// Positions from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Ranks {
    /// That of the lower limit. `None` if there are too few samples to know it.
    pub low: Option<u64>,
    /// That of the estimate.
    pub value: u64,
    /// That of the upper limit. `None` if there are too few samples to know it.
    pub high: Option<u64>,
}

/// Why there is no estimate.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// There are no samples.
    Empty,
    /// The percentile is not between 0 and 1.
    Fraction(f64),
    /// The confidence is not between 0 and 1.
    Confidence(f64),
    /// One of the samples is `NaN`.
    NotComparable,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("there are no samples"),
            Self::Fraction(fraction) => {
                write!(
                    f,
                    "the percentile has to be between 0 and 1, such as 0.99, not {fraction}"
                )
            }
            Self::Confidence(confidence) => {
                write!(
                    f,
                    "the confidence has to be between 0 and 1, such as 0.95, not {confidence}"
                )
            }
            Self::NotComparable => f.write_str("one of the samples is NaN"),
        }
    }
}

impl std::error::Error for Error {}

/// `180ms (128ms to 302ms, 95% confidence, 1000 samples)`, with `?` for an unknown limit. The
/// precision is that of the values: `{:.1}`.
impl<T: fmt::Debug> fmt::Display for Estimate<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let limit = |f: &mut fmt::Formatter<'_>, limit: &Option<T>| match limit {
            Some(limit) => limit.fmt(f),
            None => f.write_str("?"),
        };
        self.value.fmt(f)?;
        f.write_str(" (")?;
        limit(f, &self.low)?;
        f.write_str(" to ")?;
        limit(f, &self.high)?;
        // Without the decimals that are only due to rounding.
        let confidence = (self.confidence * 1e12).round() / 1e10;
        write!(f, ", {confidence}% confidence, {} samples)", self.samples)
    }
}
