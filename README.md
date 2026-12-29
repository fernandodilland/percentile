# percentile

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

Percentiles that say how sure they are: p99 with its exact confidence interval.

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

This is the same service, whose real p99 is 200 ms, measured with more and more requests
([example](examples/latency.rs)):

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

With 100 requests, the p99 was wrong by more than half, and nothing in the number tells you.
The `?` does: with so few samples, there is no way to know how high it can be.

## Usage

```sh
cargo add percentile
```

The result has `value`, `low` and `high`. The limits are `None` when the samples are not
enough. The values can be numbers, `Duration` or anything that can be compared.

| To | Use |
|---|---|
| Change the confidence, which is 95 % | `Percentile::new(0.99).confidence(0.999)` |
| Know how many samples you need for both limits | `.samples_needed()` |
| Get only the positions, if you have a histogram or sorted data | `.ranks(1000)` |

| Percentile | p50 | p90 | p95 | p99 | p99.9 |
|---|---|---|---|---|---|
| Samples needed, at 95 % | 6 | 36 | 72 | 368 | 3,688 |

To check that the p99 is below a goal, see if `high` is below it.

## Before you use it

- **The samples cannot depend on each other.** If a pause delays ten requests in a row, they
  count as one. With 1,000 requests in which every ten in a row take the same, the limits that
  promise 95 % have the real p99 only 37 % of the times.
- **It cannot fix a bad measurement.** If your load test waits for each answer before it sends
  the next request, it does not see the requests that would have waited.
- **The estimate is one of the samples.** Programs that interpolate, such as NumPy, can give
  something slightly different.
- It does not compare two versions of a program. For that, there is
  [`evenbench`](https://crates.io/crates/evenbench).

## Compared with others

[`stats-ci`](https://crates.io/crates/stats-ci) also gives intervals for quantiles, and for
means and proportions, which this crate does not do. It uses Wilson's approximation, which is
good with many samples. This is the exact probability of having the real percentile when both
promise 95 %:

| | p50, 1,000 samples | p95, 100 | p95, 1,000 | p99, 300 | p99, 1,000 | p99, 10,000 |
|---|---|---|---|---|---|---|
| `percentile` | 95.4 % | 98.3 % | 95.8 % | 98.9 % | 97.6 % | 95.6 % |
| `stats-ci` 0.1.1 | 94.6 % | 87.7 % | 94.2 % | 79.9 % | 92.7 % | 94.6 % |

With p99 and 300 samples, `percentile` only gives the lower limit.

## How it is tested

- The positions are the same as those calculated with exact fractions or with SciPy, in 1,463
  cases, from 1 sample to a trillion. In 264 of them they were also compared with
  `scipy.stats.quantile_test`.
- In 4,000 simulations with very uneven values, the limits have the real percentile as often
  as the theory says. With many repeated values, never less than promised.
- It finds the p99 of a million numbers in 4.4 ms; sorting them takes 35 ms.

The method is in Conover, *Practical Nonparametric Statistics*, section 3.2, and in David and
Nagaraja, *Order Statistics*, section 7.1. It is valid for any distribution.

## Minimum supported Rust version

Rust 1.88. The crate has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/percentile/discussions) for questions.

## License

[percentile](https://github.com/fernandodilland/percentile) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
