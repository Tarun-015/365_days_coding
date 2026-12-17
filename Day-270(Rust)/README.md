# Mini Project: Parallel Word Frequency Counter

Counts word frequencies across several documents in parallel, merges the results, and reports the most common words.

## Features

- Splits documents across worker threads.
- Normalises text (lowercase, strips punctuation) and skips stop words.
- Merges per-thread counts into a shared map with Arc and Mutex.
- Reports the top words with a BinaryHeap.
- Checks that the parallel result matches a single-threaded count.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `tokenize()` | Cleans text and splits it into words |
| `count_words()` | Counts words in one document |
| `count_parallel()` | Runs one thread per document and merges the counts |
| `top_n()` | Returns the n most frequent words |
| `tests` | Unit tests for tokenizing and parallel counting |

## Key Learnings

- Each thread builds its own local map, then locks the shared map once, which keeps lock time short.
- `Arc<Mutex<HashMap>>` safely merges results from many threads.
- A heap gives the top n words without sorting every word.
- Comparing against a single-threaded count is a simple correctness check for parallel code.
