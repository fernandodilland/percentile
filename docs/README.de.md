# percentile

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

Perzentile, die sagen, wie sicher sie sind: p99 mit seinem exakten Konfidenzintervall.

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

Hier wird derselbe Dienst, dessen echtes p99 bei 200 ms liegt, mit immer mehr Anfragen
gemessen ([Beispiel](../examples/latency.rs)):

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

Mit 100 Anfragen lag das p99 um mehr als die Hälfte daneben, und nichts an der Zahl verrät es.
Das `?` schon: Bei so wenigen Stichprobenwerten kann man nicht wissen, wie hoch es sein kann.

## Verwendung

```sh
cargo add percentile
```

Das Ergebnis hat `value`, `low` und `high`. Die Grenzen sind `None`, wenn die Stichprobenwerte
nicht ausreichen. Die Werte können Zahlen, `Duration` oder alles sein, was sich vergleichen
lässt.

| Um | Nimm |
|---|---|
| Die Konfidenz zu ändern, die 95 % beträgt | `Percentile::new(0.99).confidence(0.999)` |
| Zu erfahren, wie viele Stichprobenwerte du für beide Grenzen brauchst | `.samples_needed()` |
| Nur die Positionen zu bekommen, bei einem Histogramm oder sortierten Daten | `.ranks(1000)` |

| Perzentil | p50 | p90 | p95 | p99 | p99.9 |
|---|---|---|---|---|---|
| Nötige Stichprobenwerte bei 95 % | 6 | 36 | 72 | 368 | 3.688 |

Um zu prüfen, ob das p99 unter einem Ziel liegt, sieh nach, ob `high` darunter liegt.

## Bevor du es verwendest

- **Die Stichprobenwerte dürfen nicht voneinander abhängen.** Wenn eine Pause zehn Anfragen
  hintereinander verzögert, zählen sie als eine. Bei 1.000 Anfragen, bei denen je zehn
  aufeinanderfolgende gleich lange dauern, enthalten die Grenzen, die 95 % versprechen, das
  echte p99 nur in 37 % der Fälle.
- **Es kann eine schlechte Messung nicht reparieren.** Wenn dein Lasttest auf jede Antwort
  wartet, bevor er die nächste Anfrage sendet, sieht er die Anfragen nicht, die gewartet
  hätten.
- **Der Schätzwert ist einer der Stichprobenwerte.** Programme, die interpolieren, etwa NumPy,
  können etwas leicht anderes liefern.
- Es vergleicht nicht zwei Versionen eines Programms. Dafür gibt es
  [`evenbench`](https://crates.io/crates/evenbench).

## Im Vergleich mit anderen

[`stats-ci`](https://crates.io/crates/stats-ci) liefert ebenfalls Intervalle für Quantile und
außerdem für Mittelwerte und Anteile, was dieses Crate nicht tut. Es verwendet die Näherung
von Wilson, die bei vielen Stichprobenwerten gut ist. Dies ist die exakte Wahrscheinlichkeit,
das echte Perzentil einzuschließen, wenn beide 95 % versprechen:

| | p50, 1.000 Werte | p95, 100 | p95, 1.000 | p99, 300 | p99, 1.000 | p99, 10.000 |
|---|---|---|---|---|---|---|
| `percentile` | 95,4 % | 98,3 % | 95,8 % | 98,9 % | 97,6 % | 95,6 % |
| `stats-ci` 0.1.1 | 94,6 % | 87,7 % | 94,2 % | 79,9 % | 92,7 % | 94,6 % |

Bei p99 und 300 Stichprobenwerten liefert `percentile` nur die untere Grenze.

## Wie es getestet wird

- Die Positionen stimmen mit den mit exakten Brüchen oder mit SciPy berechneten überein, in
  1.463 Fällen, von 1 Stichprobenwert bis zu einer Billion. In 264 davon wurden sie auch mit
  `scipy.stats.quantile_test` verglichen.
- In 4.000 Simulationen mit sehr ungleich verteilten Werten enthalten die Grenzen das echte
  Perzentil so oft, wie die Theorie sagt. Bei vielen mehrfach vorkommenden Werten nie seltener
  als versprochen.
- Es findet das p99 von einer Million Zahlen in 4,4 ms; sie zu sortieren dauert 35 ms.

Die Methode steht in Conover, *Practical Nonparametric Statistics*, Abschnitt 3.2, und in
David und Nagaraja, *Order Statistics*, Abschnitt 7.1. Sie gilt für jede Verteilung.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/percentile/discussions) für
Fragen.

## Lizenz

[percentile](https://github.com/fernandodilland/percentile) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
