# Appendix B. Reading and testing Prolog programs

## B.1 A declarative language with an execution strategy
A relation describes which tuples hold; its clauses also guide an implementation's search. Prolog is useful when a problem naturally becomes a collection of terms, relations, and queries, but logical equivalence alone does not guarantee similar termination.

## B.2 Ask for one solution or more
Load a small set of clauses and query a relation with an unknown argument. See which substitutions appear on backtracking, and measure whether asking for all answers terminates rather than checking only the first.

## B.3 Distinguish symbols, variables, and terms
An unquoted lowercase word typically denotes an atom; a capitalized identifier denotes a variable. Terms have a principal functor and ordered arguments, so different arities identify different predicates.

### Parse operator forms
Operator declarations describe precedence and associativity, not new inference rules. Parenthesize or use the underlying functor notation when the parse would otherwise be ambiguous.

### Understand list decomposition
A nonempty list can unify against a head and tail; the empty list is the usual base case. Use this structure for recursive relations, and specify which arguments should already be instantiated.

## B.4 Evaluate only when requested
Arithmetic evaluation and term unification differ. The term `1+2` does not unify with the numeral `3`, while `X is 1+2` evaluates its right side and unifies the resulting number with `X`.

## B.5 Read and revise the clause database carefully
Database operations can reflect changing observations or temporary results, but mutation can make repeated queries depend on order. Prefer passing state as an argument when replay and reasoning matter.

### Inspect programs as data
Meta-programming can traverse clause bodies or record a search explanation. Separate trusted interpreter operators from ordinary object-language predicates and define the fragment your interpreter actually handles.

### Keep shared mutable state constrained
A global slot can cache a result, but its visibility and lifetime differ from a logical variable. Document reset, backtracking behavior, and what happens when multiple queries use it.

## B.6 Collect substitutions with the right semantics
Choose whether duplicates matter, how answers are ordered, and what to return for zero successes. A collection of all answers presupposes that enumeration can finish.

## B.7 Delimit effects from inference
Reading and writing are actions outside pure relational truth. Keep parsing and output at a boundary so that the core relation can be tested without external input streams.

## B.8 Understand pruning and its obligations
A cut commits to choices made earlier in the current predicate invocation and can prevent later answers. Use it only when you can state whether pruning is an optimization or a semantic choice, and test queries in all intended modes.

## Worked example and review
For `label(copper, warm).` and `label(iron, cool).`, the query `label(Item, Tone)` has two substitutions. A query such as `findall(Tone, label(Item, Tone), Tones)` can collect the two tones, but does not deduplicate them in general.

**Q: Why does swapping two goals sometimes change termination?** The usual search selects goals in a particular order; an infinite branch reached before a binding-producing goal may hide solutions despite declarative equivalence.
