# percentile

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![crates.io downloads](https://img.shields.io/crates/d/percentile?style=social&logo=rust)](https://crates.io/crates/percentile)
[![docs.rs](https://img.shields.io/docsrs/percentile?style=social&logo=docsdotrs)](https://docs.rs/percentile)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/percentile/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/percentile/actions/workflows/ci.yml)

Des percentiles qui disent à quel point ils sont sûrs : le p99 avec son intervalle de
confiance exact.

```rust
use percentile::Percentile;

let p99 = Percentile::new(0.99).of(&mut latencies)?;
println!("{p99:.0}");
```

Voici le même service, dont le p99 réel est de 200 ms, mesuré avec de plus en plus de requêtes
([exemple](../examples/latency.rs)) :

```text
74ms (70ms to ?, 95% confidence, 100 samples)
214ms (166ms to 343ms, 95% confidence, 1000 samples)
190ms (179ms to 209ms, 95% confidence, 10000 samples)
197ms (191ms to 203ms, 95% confidence, 100000 samples)
```

Avec 100 requêtes, le p99 était faux de plus de moitié, et rien dans le nombre ne vous le dit.
Le `?` le dit : avec si peu d'échantillons, il n'y a aucun moyen de savoir jusqu'où il peut
monter.

## Utilisation

```sh
cargo add percentile
```

Le résultat a `value`, `low` et `high`. Les limites valent `None` quand les échantillons ne
suffisent pas. Les valeurs peuvent être des nombres, des `Duration` ou tout ce qui peut être
comparé.

| Pour | Utilisez |
|---|---|
| Changer la confiance, qui est de 95 % | `Percentile::new(0.99).confidence(0.999)` |
| Savoir combien d'échantillons il vous faut pour les deux limites | `.samples_needed()` |
| Obtenir seulement les positions, si vous avez un histogramme ou des données triées | `.ranks(1000)` |

| Percentile | p50 | p90 | p95 | p99 | p99,9 |
|---|---|---|---|---|---|
| Échantillons nécessaires, à 95 % | 6 | 36 | 72 | 368 | 3 688 |

Pour vérifier que le p99 est sous un objectif, regardez si `high` est en dessous.

## Avant de l'utiliser

- **Les échantillons ne doivent pas dépendre les uns des autres.** Si une pause retarde dix
  requêtes d'affilée, elles comptent pour une seule. Avec 1 000 requêtes dans lesquelles chaque
  série de dix consécutives prend le même temps, les limites qui promettent 95 % ne
  contiennent le p99 réel que 37 % du temps.
- **Il ne peut pas réparer une mauvaise mesure.** Si votre test de charge attend chaque réponse
  avant d'envoyer la requête suivante, il ne voit pas les requêtes qui auraient attendu.
- **L'estimation est l'un des échantillons.** Les programmes qui interpolent, comme NumPy,
  peuvent donner un résultat légèrement différent.
- Il ne compare pas deux versions d'un programme. Pour cela, il y a
  [`evenbench`](https://crates.io/crates/evenbench).

## Comparé à d'autres

[`stats-ci`](https://crates.io/crates/stats-ci) donne aussi des intervalles pour les
quantiles, ainsi que pour les moyennes et les proportions, ce que ce crate ne fait pas. Il
utilise l'approximation de Wilson, qui est bonne avec beaucoup d'échantillons. Voici la
probabilité exacte de contenir le percentile réel quand tous deux promettent 95 % :

| | p50, 1 000 échantillons | p95, 100 | p95, 1 000 | p99, 300 | p99, 1 000 | p99, 10 000 |
|---|---|---|---|---|---|---|
| `percentile` | 95,4 % | 98,3 % | 95,8 % | 98,9 % | 97,6 % | 95,6 % |
| `stats-ci` 0.1.1 | 94,6 % | 87,7 % | 94,2 % | 79,9 % | 92,7 % | 94,6 % |

Avec le p99 et 300 échantillons, `percentile` ne donne que la limite inférieure.

## Comment il est testé

- Les positions sont les mêmes que celles calculées avec des fractions exactes ou avec SciPy,
  dans 1 463 cas, de 1 échantillon à mille milliards. Dans 264 d'entre eux, elles ont aussi été
  comparées à `scipy.stats.quantile_test`.
- Dans 4 000 simulations avec des valeurs très inégales, les limites contiennent le percentile
  réel aussi souvent que le dit la théorie. Avec beaucoup de valeurs répétées, jamais moins que
  promis.
- Il trouve le p99 d'un million de nombres en 4,4 ms ; les trier prend 35 ms.

La méthode se trouve dans Conover, *Practical Nonparametric Statistics*, section 3.2, et dans
David et Nagaraja, *Order Statistics*, section 7.1. Elle est valable pour n'importe quelle
distribution.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/percentile/discussions) pour
vos questions.

## Licence

[percentile](https://github.com/fernandodilland/percentile) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
