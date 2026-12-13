# Start here

An intelligent program can represent the same problem in several ways. Before choosing an algorithm, ask what a state, a fact, or an observation means. A clever search cannot fix a model that has forgotten which states are legal, and a fast proof procedure cannot infer facts that were never encoded.

![Meaning, mechanism, and evidence](images/representations.svg)

## Query unification lab

Two expressions may match if the same variables can be bound consistently. The [finite-term unification lab](examples/unification.md) uses an occurs check to reject cyclic terms. It also distinguishes a most general symbolic answer from a particular grounded answer.

[Python unification](examples/unification.py) · [Rust unification](examples/unification.rs)

## Bounded search lab

Iterative deepening trades repeated work for a smaller frontier. In the [tiny maze lab](examples/bounded_search.md), increase the path bound until a route fits and verify the move count against breadth-first search.

[Python bounded search](examples/bounded_search.py) · [Rust bounded search](examples/bounded_search.rs)

## Reading routes

- Read [Chapter 2](chapters/02.md) for clauses and proofs; then [Chapter 6](chapters/06.md) to make inference inspectable.
- Read [Chapter 4](chapters/04.md) before [Chapter 8](chapters/08.md) to see how search becomes planning when operators change a world model.
- Compare [assumptions](chapters/09.md) and [probability](chapters/10.md) before choosing a way to express incomplete knowledge.
