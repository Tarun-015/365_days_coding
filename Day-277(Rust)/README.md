# Sorting and Searching

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | sort and sort_unstable | Built-in sorting |
| 2 | sort_by and sort_by_key | Custom ordering, including floats |
| 3 | binary_search | Fast lookup in sorted data |
| 4 | Writing a sort | Merge sort from scratch |

## Key Learnings

- `sort` is stable (equal items keep their order); `sort_unstable` is usually faster.
- Floats need `partial_cmp` or `total_cmp` because NaN breaks a total order.
- `binary_search` returns `Ok(index)` or `Err(insert_position)`, and needs sorted data.
- Merge sort is O(n log n) and stable, the same guarantee as Rust's built-in sort.
