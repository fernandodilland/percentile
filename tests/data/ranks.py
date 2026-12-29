"""Writes in ranks.txt the positions of the limits of many percentiles.

Up to 400 samples, by adding up the binomial distribution with exact fractions, and comparing
with scipy.stats.quantile_test. From there, with the binomial distribution of SciPy.
"""
from fractions import Fraction as F
from math import comb
import numpy as np
from scipy.stats import binom, quantile_test

def exact(n, p, a):
    p, a = F(p), F(a)
    q, sum, low = 1 - p, F(0), 0
    for k in range(n + 1):
        sum += comb(n, k) * p**k * q**(n - k)
        if sum > a:
            break
        low = k + 1
    sum, high = F(0), n + 1
    for k in range(n, -1, -1):
        sum += comb(n, k) * p**k * q**(n - k)
        if sum > a:
            break
        high = k
    return low, high

def approximate(n, p, a):
    low = int(binom.ppf(a, n, p))
    while binom.cdf(low, n, p) <= a: low += 1
    while low > 0 and binom.cdf(low - 1, n, p) > a: low -= 1
    high = int(binom.isf(a, n, p)) + 1
    while binom.sf(high - 1, n, p) > a: high += 1
    while high > 0 and binom.sf(high - 2, n, p) <= a: high -= 1
    return low, high

ps = [0.0001, 0.01, 0.1, 0.25, 0.5, 0.7, 0.9, 0.95, 0.99, 0.999, 0.99999]
confidences = [0.5, 0.8, 0.9, 0.95, 0.99, 0.999, 1 - 1e-9]
lines, checked = [], 0
for n in [1, 2, 3, 5, 6, 10, 20, 36, 37, 100, 300, 367, 368, 1000, 3688, 10**5, 10**6 + 1, 10**9, 10**12]:
    for p in ps:
        for confidence in confidences:
            a = (1 - confidence) / 2
            if n <= 400:
                low, high = exact(n, p, a)
                assert (low, high) == approximate(n, p, a), (n, p, confidence)
                if 1 < n <= 400 and confidence in (0.8, 0.95):
                    ci = quantile_test(np.arange(1, n + 1), p=p).confidence_interval(confidence)
                    theirs = [None if np.isnan(x) else int(x) for x in (ci.low, ci.high)]
                    assert theirs == [low or None, None if high > n else high], (n, p, confidence, theirs, low, high)
                    checked += 1
            else:
                low, high = approximate(n, p, a)
            lines.append(f"{n} {p!r} {confidence!r} {low} {high}")
open('ranks.txt', 'w').write('\n'.join(lines) + '\n')
print(len(lines), 'cases,', checked, 'compared with quantile_test')
