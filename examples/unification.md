# Query unification lab

Unification solves equations between terms, not arithmetic equations. It compares function symbols and arities, breaks matching compounds into argument equations, and binds variables. Newly processed equations are evaluated under the bindings so far, which makes an indirect cycle visible.

[Python](unification.py) · [Rust](unification.rs)

```sh
python3 examples/unification.py
rustc --edition=2021 examples/unification.rs -o /tmp/unification
/tmp/unification
rustc --edition=2021 --test examples/unification.rs -o /tmp/unification-tests
/tmp/unification-tests
```

```text
checked 144 unary pairs against ground enumeration
pair(X,Y) with pair(f(Y),a): X=f(a), Y=a
pair(X,Y) with pair(f(Y),X): no finite unifier
```

The second query implies both Y = X and X = f(Y). Substituting one equation into the other produces X = f(X). No finite tree can be a proper subtree of itself. Some logic implementations instead operate over rational trees, which allow cyclic graph representations of infinite regular terms. This lab explicitly rejects such cycles with the occurs check. Variables with the same identifier are the same variable; when using this routine across independent clauses, give each clause invocation fresh identifiers first.

The independent oracle for the 12 × 12 unary fixtures assigns X and Y all values of the form f repeated zero, one, or two times over a or b. It compares only counts and final symbols, without using substitution or unification. This bound is complete for **one equation between two unary chains of length at most two**: strip the shared prefix, then either compare terminal constants, assign the variable to a ground chain of depth at most two, equate two variables up to a depth difference at most two, or encounter a variable equated to its own strict extension. It is not a completeness bound for arbitrary terms or systems of equations. Separate compound fixtures check a successful composition, an indirect cycle, uneven arity, and a repeated-variable contradiction. For every successful unary result, both sides are also checked for equality after applying the returned normalized bindings.
