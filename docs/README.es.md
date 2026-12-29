# percentile

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

Percentiles que dicen qué tan seguros son: el p99 con su intervalo de confianza exacto.

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

Este es el mismo servicio, cuyo p99 real es 200 ms, medido con cada vez más peticiones
([ejemplo](../examples/latency.rs)):

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

Con 100 peticiones, el p99 se equivocó por más de la mitad, y nada en el número lo dice. El
`?` sí: con tan pocas muestras, no hay forma de saber qué tan alto puede ser.

## Uso

```sh
cargo add percentile
```

El resultado trae `value`, `low` y `high`. Los límites son `None` cuando no alcanzan las
muestras. Los valores pueden ser números, `Duration` o cualquier cosa que se pueda comparar.

| Para | Usa |
|---|---|
| Cambiar la confianza, que es 95 % | `Percentile::new(0.99).confidence(0.999)` |
| Saber cuántas muestras necesitas para los dos límites | `.samples_needed()` |
| Obtener solo las posiciones, si tienes un histograma o datos ordenados | `.ranks(1000)` |

| Percentil | p50 | p90 | p95 | p99 | p99.9 |
|---|---|---|---|---|---|
| Muestras necesarias, al 95 % | 6 | 36 | 72 | 368 | 3,688 |

Para revisar que el p99 cumple una meta, mira si `high` queda debajo de ella.

## Antes de usarla

- **Las muestras no pueden depender unas de otras.** Si una pausa retrasa diez peticiones
  seguidas, cuentan como una. Con 1,000 peticiones en que cada diez seguidas
  tardan lo mismo, los límites que prometen 95 % tienen el p99 real solo 37 % de las veces.
- **No arregla una mala medición.** Si tu prueba de carga espera cada respuesta antes de mandar
  la siguiente petición, no ve las peticiones que habrían esperado.
- **La estimación es una de las muestras.** Los programas que interpolan, como NumPy, pueden dar
  algo un poco distinto.
- No compara dos versiones de un programa. Para eso está
  [`evenbench`](https://crates.io/crates/evenbench).

## Comparada con otras

[`stats-ci`](https://crates.io/crates/stats-ci) también da intervalos para cuantiles, y para
medias y proporciones, que esta no hace. Usa la aproximación de Wilson, que es buena con
muchas muestras. Esta es la probabilidad exacta de tener el percentil real cuando las dos
prometen 95 %:

| | p50, 1,000 muestras | p95, 100 | p95, 1,000 | p99, 300 | p99, 1,000 | p99, 10,000 |
|---|---|---|---|---|---|---|
| `percentile` | 95.4 % | 98.3 % | 95.8 % | 98.9 % | 97.6 % | 95.6 % |
| `stats-ci` 0.1.1 | 94.6 % | 87.7 % | 94.2 % | 79.9 % | 92.7 % | 94.6 % |

Con p99 y 300 muestras, `percentile` solo da el límite inferior.

## Cómo se prueba

- Las posiciones son iguales a las calculadas con fracciones exactas o con SciPy, en 1,463
  casos, de 1 muestra a un billón. En 264 también se compararon con
  `scipy.stats.quantile_test`.
- En 4,000 simulaciones con valores muy desiguales, los límites tienen el percentil real tan
  seguido como dice la teoría. Con muchos valores repetidos, nunca menos de lo prometido.
- Encuentra el p99 de un millón de números en 4.4 ms; ordenarlos toma 35 ms.

El método está en Conover, *Practical Nonparametric Statistics*, sección 3.2, y en David y
Nagaraja, *Order Statistics*, sección 7.1. Vale para cualquier distribución.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/percentile/discussions) para las preguntas.

## Licencia

[percentile](https://github.com/fernandodilland/percentile) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
