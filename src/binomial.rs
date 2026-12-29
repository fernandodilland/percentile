//! The exact binomial distribution.
// The comparison in `deviance` is meant to be exact: the next term no longer changes the sum.
#![allow(clippy::cast_precision_loss, clippy::float_cmp)]

use std::f64::consts::TAU;

/// The largest `rank` for which having fewer than `rank` successes in `n` trials has at most
/// this probability. It has to be less than 0.5.
pub(crate) fn lowest(n: u64, p: f64, q: f64, probability: f64) -> u64 {
    // The first number of successes that counts. Those before are too rare to change the sum.
    let negligible = probability.ln() - 60.0;
    let (mut x, mut end) = (0, n);
    while x < end {
        let middle = u64::midpoint(x, end);
        if (middle as f64) < n as f64 * p && ln_exactly(n, p, q, middle) < negligible {
            x = middle + 1;
        } else {
            end = middle;
        }
    }
    let mut exactly = ln_exactly(n, p, q, x).exp();
    let mut sum = exactly;
    while sum <= probability && x < n {
        exactly *= (n - x) as f64 / (x + 1) as f64 * (p / q);
        x += 1;
        sum += exactly;
    }
    x
}

/// The logarithm of the probability of exactly `x` successes.
///
/// It is the method of C. Loader, "Fast and accurate computation of binomial
/// probabilities", 2000, <https://www.r-project.org/doc/reports/CLoader-dbinom-2002.pdf>.
/// With factorials, the largest numbers would cancel out and take the decimals with them.
fn ln_exactly(n: u64, p: f64, q: f64, x: u64) -> f64 {
    let (trials, successes, failures) = (n as f64, x as f64, (n - x) as f64);
    if x == 0 {
        return if q > 0.5 {
            trials * (-p).ln_1p()
        } else {
            trials * q.ln()
        };
    }
    if x == n {
        return trials * p.ln();
    }
    stirling_error(n)
        - stirling_error(x)
        - stirling_error(n - x)
        - deviance(successes, trials * p)
        - deviance(failures, trials * q)
        + 0.5 * (trials / (TAU * successes * failures)).ln()
}

/// The logarithm of `n!` minus that of Stirling's approximation.
fn stirling_error(n: u64) -> f64 {
    let number = n as f64;
    if n < 16 {
        let factorial: f64 = (1..=n).map(|i| i as f64).product();
        return factorial.ln() - 0.5 * (TAU * number).ln() - number * number.ln() + number;
    }
    let square = number * number;
    let series = 1.0 / 1260.0 - (1.0 / 1680.0 - 1.0 / 1188.0 / square) / square;
    (1.0 / 12.0 - (1.0 / 360.0 - series / square) / square) / number
}

/// `x * ln(x / mean) + mean - x`, without cancellation when both are near.
fn deviance(x: f64, mean: f64) -> f64 {
    let difference = x - mean;
    if difference.abs() > 0.1 * (x + mean) {
        return x * (x / mean).ln() - difference;
    }
    let v = difference / (x + mean);
    let mut sum = difference * v;
    let mut power = 2.0 * x * v;
    for i in 1.. {
        power *= v * v;
        let next = sum + power / f64::from(2 * i + 1);
        if next == sum {
            break;
        }
        sum = next;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::ln_exactly;

    #[test]
    fn all_the_probabilities_add_up_to_one() {
        for (n, p) in [(1, 0.3), (15, 0.9), (400, 0.02), (1000, 0.5)] {
            let sum: f64 = (0..=n).map(|x| ln_exactly(n, p, 1.0 - p, x).exp()).sum();
            assert!((sum - 1.0).abs() < 1e-12, "{sum} for {n} and {p}");
        }
    }
}
