# percentile

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

会说明自己有多可靠的百分位数：带精确置信区间的 p99。

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

下面是同一个服务，其真实的 p99 为 200 ms，用越来越多的请求去测量（[示例](../examples/latency.rs)）：

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

只有 100 个请求时，p99 的偏差超过一半，而数字本身看不出任何端倪。`?` 则能告诉你：样本这么少，无法知道它可能高到什么程度。

## 用法

```sh
cargo add percentile
```

结果包含 `value`、`low` 和 `high`。当样本不够时，上下限为 `None`。数值可以是数字、`Duration` 或任何可比较的类型。

| 目的 | 使用 |
|---|---|
| 修改置信水平（默认为 95 %） | `Percentile::new(0.99).confidence(0.999)` |
| 了解同时得到上下限需要多少样本 | `.samples_needed()` |
| 只获取位置，适用于手头是直方图或已排序数据的情况 | `.ranks(1000)` |

| 百分位数 | p50 | p90 | p95 | p99 | p99.9 |
|---|---|---|---|---|---|
| 置信水平 95 % 时所需样本数 | 6 | 36 | 72 | 368 | 3,688 |

要检查 p99 是否低于某个目标，看 `high` 是否低于该目标即可。

## 使用之前

- **样本之间不能相互依赖。** 如果一次停顿连续拖慢了十个请求，它们只能算作一个。在 1,000 个请求中，如果每连续十个耗时相同，那么承诺 95 % 的上下限只有 37 % 的情况包含真实的 p99。
- **它无法修正错误的测量。** 如果你的负载测试要等收到每个响应后才发送下一个请求，它就看不到那些本应处于等待中的请求。
- **估计值是样本中的某一个。** 会做插值的程序（例如 NumPy）给出的结果可能略有不同。
- 它不比较程序的两个版本。这类需求可以用 [`evenbench`](https://crates.io/crates/evenbench)。

## 与其他实现比较

[`stats-ci`](https://crates.io/crates/stats-ci) 也给出分位数的区间，还支持均值和比例，这是本 crate 不做的。它使用 Wilson 近似，在样本很多时效果不错。当两者都承诺 95 % 时，区间包含真实百分位数的精确概率如下：

| | p50，1,000 个样本 | p95，100 | p95，1,000 | p99，300 | p99，1,000 | p99，10,000 |
|---|---|---|---|---|---|---|
| `percentile` | 95.4 % | 98.3 % | 95.8 % | 98.9 % | 97.6 % | 95.6 % |
| `stats-ci` 0.1.1 | 94.6 % | 87.7 % | 94.2 % | 79.9 % | 92.7 % | 94.6 % |

对于 p99 和 300 个样本，`percentile` 只给出下限。

## 它是如何测试的

- 在 1,463 个用例中，位置与用精确分数或 SciPy 计算的结果相同，样本数从 1 个到一万亿个。其中 264 个用例还与 `scipy.stats.quantile_test` 进行了比较。
- 在数值极不均匀的 4,000 次模拟中，上下限包含真实百分位数的频率与理论一致。当存在大量重复值时，从不低于承诺值。
- 它在一百万个数中找出 p99 需要 4.4 ms；把它们排序则需要 35 ms。

该方法见 Conover 的 *Practical Nonparametric Statistics* 第 3.2 节，以及 David 和 Nagaraja 的 *Order Statistics* 第 7.1 节。它适用于任意分布。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/percentile/discussions) 提问。

## 许可证

[percentile](https://github.com/fernandodilland/percentile) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
