# percentile

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

Percentis que dizem o quanto são confiáveis: o p99 com seu intervalo de confiança exato.

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

Este é o mesmo serviço, cujo p99 real é de 200 ms, medido com cada vez mais requisições
([exemplo](../examples/latency.rs)):

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

Com 100 requisições, o p99 errava por mais da metade, e nada no número avisa você. O `?`
avisa: com tão poucas amostras, não há como saber quão alto ele pode ser.

## Uso

```sh
cargo add percentile
```

O resultado tem `value`, `low` e `high`. Os limites são `None` quando as amostras não são
suficientes. Os valores podem ser números, `Duration` ou qualquer coisa que se possa
comparar.

| Para | Use |
|---|---|
| Mudar a confiança, que é de 95% | `Percentile::new(0.99).confidence(0.999)` |
| Saber de quantas amostras você precisa para ter os dois limites | `.samples_needed()` |
| Obter só as posições, se você tem um histograma ou dados ordenados | `.ranks(1000)` |

| Percentil | p50 | p90 | p95 | p99 | p99,9 |
|---|---|---|---|---|---|
| Amostras necessárias, a 95% | 6 | 36 | 72 | 368 | 3.688 |

Para verificar que o p99 está abaixo de uma meta, veja se `high` está abaixo dela.

## Antes de usar

- **As amostras não podem depender umas das outras.** Se uma pausa atrasa dez requisições
  seguidas, elas contam como uma. Com 1.000 requisições em que cada dez seguidas demoram o
  mesmo, os limites que prometem 95% contêm o p99 real só 37% das vezes.
- **Ele não conserta uma medição ruim.** Se o seu teste de carga espera cada resposta antes de
  enviar a próxima requisição, ele não vê as requisições que teriam esperado.
- **A estimativa é uma das amostras.** Programas que interpolam, como o NumPy, podem dar algo
  um pouco diferente.
- Ele não compara duas versões de um programa. Para isso, existe o
  [`evenbench`](https://crates.io/crates/evenbench).

## Comparado com outros

O [`stats-ci`](https://crates.io/crates/stats-ci) também dá intervalos para quantis, e para
médias e proporções, o que este crate não faz. Ele usa a aproximação de Wilson, que é boa com
muitas amostras. Esta é a probabilidade exata de conter o percentil real quando ambos
prometem 95%:

| | p50, 1.000 amostras | p95, 100 | p95, 1.000 | p99, 300 | p99, 1.000 | p99, 10.000 |
|---|---|---|---|---|---|---|
| `percentile` | 95,4% | 98,3% | 95,8% | 98,9% | 97,6% | 95,6% |
| `stats-ci` 0.1.1 | 94,6% | 87,7% | 94,2% | 79,9% | 92,7% | 94,6% |

Com p99 e 300 amostras, o `percentile` dá só o limite inferior.

## Como é testado

- As posições são as mesmas que as calculadas com frações exatas ou com o SciPy, em 1.463
  casos, de 1 amostra a um trilhão. Em 264 deles, elas também foram comparadas com
  `scipy.stats.quantile_test`.
- Em 4.000 simulações com valores muito desiguais, os limites contêm o percentil real com a
  frequência que a teoria diz. Com muitos valores repetidos, nunca menos do que o prometido.
- Encontra o p99 de um milhão de números em 4,4 ms; ordená-los leva 35 ms.

O método está em Conover, *Practical Nonparametric Statistics*, seção 3.2, e em David e
Nagaraja, *Order Statistics*, seção 7.1. Vale para qualquer distribuição.

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/percentile/discussions) para
perguntas.

## Licença

O [percentile](https://github.com/fernandodilland/percentile) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
