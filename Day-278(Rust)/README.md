# Mini Project: Bootstrap Statistics Tool

A command-line tool that estimates confidence intervals with the bootstrap, built from scratch with its own random number generator. It is the Rust version of Day 12 of my 100 Days of Data Science.

## Features

- Implements a seedable xorshift random number generator (no external crates).
- Resamples data with replacement thousands of times.
- Gives percentile bootstrap confidence intervals for any statistic passed as a closure.
- Computes the mean, median and a trimmed mean of skewed data.
- Includes unit tests for the generator, statistics and interval coverage.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `Rng::next_u64()` | Xorshift64* pseudo-random numbers |
| `Rng::below()` | Uniform random index |
| `resample()` | One bootstrap sample with replacement |
| `bootstrap_ci()` | Percentile confidence interval for any statistic |
| `mean / median / trimmed_mean` | Statistics to bootstrap |
| `tests` | Unit tests, including a coverage check |

## Key Learnings

- The bootstrap estimates uncertainty by resampling the data itself instead of using a formula.
- Passing the statistic as a closure makes one function work for the mean, median or anything else.
- A seedable generator makes results reproducible, which matters for both testing and science.
- A coverage test checks that a 95% interval actually contains the true value about 95% of the time.
