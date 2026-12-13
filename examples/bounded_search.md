# Bounded search on a tiny maze

On an unweighted grid, iterative deepening runs depth-first search with depth limits 0, 1, and so on. It stores just the current path in each recursive call (a bit mask here), not a global closed set. Reaching a position by a different path can change which moves remain available. Resetting the frontier between bounds can repeat work but avoids retaining a breadth-first queue.

[Python](bounded_search.py) · [Rust](bounded_search.rs)

```sh
python3 examples/bounded_search.py
rustc --edition=2021 examples/bounded_search.rs -o /tmp/bounded-search
/tmp/bounded-search
rustc --edition=2021 --test examples/bounded_search.rs -o /tmp/bounded-search-test
/tmp/bounded-search-test
```

```text
maze/start/goal fixtures: 41472
ring shortest move count: 4
middle cell is blocked: True
```

The shortest solution in a finite unit-cost graph has no repeated vertex. With m open cells we can safely stop after testing m−1 edges. The first successful bound is its shortest move count. For unequal costs a minimum number of moves need not minimize cost. The tests compare all 512 open-cell masks and all 81 start/goal pairs against a separate breadth-first distance oracle, including empty mazes, blocked endpoints, and start equal to goal.
