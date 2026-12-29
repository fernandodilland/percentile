# percentile

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

どれくらい確かかがわかるパーセンタイルです。p99 を、その厳密な信頼区間とともに示します。

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

次は、真の p99 が 200 ms である同じサービスを、リクエスト数を増やしながら計測したものです（[例](../examples/latency.rs)）。

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

100 件のリクエストでは p99 が半分以上もずれていましたが、数値を見ただけではわかりません。`?` を見ればわかります。標本がこれほど少ないと、どこまで高い可能性があるのかを知る方法がないのです。

## 使い方

```sh
cargo add percentile
```

結果には `value`、`low`、`high` があります。標本が足りない場合、限界値は `None` になります。値には、数値、`Duration`、その他比較できるものなら何でも使えます。

| やりたいこと | 使うもの |
|---|---|
| 信頼水準（95 %）を変える | `Percentile::new(0.99).confidence(0.999)` |
| 両方の限界値を得るのに必要な標本数を知る | `.samples_needed()` |
| ヒストグラムや並べ替え済みのデータがあり、位置だけを得る | `.ranks(1000)` |

| パーセンタイル | p50 | p90 | p95 | p99 | p99.9 |
|---|---|---|---|---|---|
| 95 % で必要な標本数 | 6 | 36 | 72 | 368 | 3,688 |

p99 が目標を下回っていることを確かめるには、`high` が目標より下かどうかを見てください。

## 使う前に

- **標本は互いに独立していなければなりません。** 一時停止で十件のリクエストが続けて遅れた場合、それらは一件分にしかなりません。連続する十件がすべて同じ時間になる 1,000 件のリクエストでは、95 % を約束する限界値が真の p99 を含むのは 37 % の割合にすぎません。
- **不適切な計測は直せません。** 負荷テストが各応答を待ってから次のリクエストを送る場合、本来なら待たされていたはずのリクエストは見えません。
- **推定値は標本の一つです。** NumPy のように補間するプログラムでは、少し異なる値になることがあります。
- プログラムの二つの版を比較するものではありません。そのためには [`evenbench`](https://crates.io/crates/evenbench) があります。

## ほかとの比較

[`stats-ci`](https://crates.io/crates/stats-ci) も分位点の区間を返し、さらにこのクレートにはない平均と比率の区間も扱います。使っているのは Wilson の近似で、標本が多い場合には良好です。次は、両方が 95 % を約束するときに、区間が真のパーセンタイルを含む厳密な確率です。

| | p50、標本 1,000 | p95、100 | p95、1,000 | p99、300 | p99、1,000 | p99、10,000 |
|---|---|---|---|---|---|---|
| `percentile` | 95.4 % | 98.3 % | 95.8 % | 98.9 % | 97.6 % | 95.6 % |
| `stats-ci` 0.1.1 | 94.6 % | 87.7 % | 94.2 % | 79.9 % | 92.7 % | 94.6 % |

p99 で標本が 300 個の場合、`percentile` は下限だけを返します。

## テスト方法

- 位置は、1 個から一兆個までの標本を含む 1,463 件で、厳密な分数や SciPy で計算した値と一致します。そのうち 264 件は `scipy.stats.quantile_test` とも比較しています。
- 非常に偏った値を使った 4,000 回のシミュレーションでは、限界値が真のパーセンタイルを含む頻度は理論どおりです。重複する値が多い場合でも、約束を下回ることはありません。
- 百万個の数値の p99 を 4.4 ms で求めます。並べ替えると 35 ms かかります。

手法は、Conover の *Practical Nonparametric Statistics* の 3.2 節と、David と Nagaraja の *Order Statistics* の 7.1 節にあります。どんな分布に対しても有効です。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/percentile/discussions) をご利用ください。

## ライセンス

[percentile](https://github.com/fernandodilland/percentile) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
