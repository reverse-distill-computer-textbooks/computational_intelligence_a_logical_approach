"""Finite syntactic unification over variables, constants and function symbols."""
from itertools import product


def var(i):
    return ("var", i)


def term(symbol, *args):
    return (symbol, *args)


def apply(t, subst):
    if t[0] == "var":
        return apply(subst[t[1]], subst) if t[1] in subst else t
    return (t[0], *(apply(a, subst) for a in t[1:]))


def occurs(i, t):
    return t[1] == i if t[0] == "var" else any(occurs(i, a) for a in t[1:])


def unify(left, right):
    subst, pending = {}, [(left, right)]
    while pending:
        a, b = (apply(t, subst) for t in pending.pop())
        if a == b:
            continue
        if b[0] == "var" and a[0] != "var":
            a, b = b, a
        if a[0] == "var":
            if occurs(a[1], b):
                return None
            subst[a[1]] = b
        elif a[0] != b[0] or len(a) != len(b):
            return None
        else:
            pending.extend(zip(a[1:], b[1:]))
    return {i: apply(t, subst) for i, t in sorted(subst.items())}


def shape(t):
    """Convert unary fixture terms to (f-prefix length, tail symbol)."""
    depth = 0
    while t[0] == "f":
        t = t[1]
        depth += 1
    return depth, t


def oracle(left, right):
    d1, tail1 = shape(left)
    d2, tail2 = shape(right)
    pool = list(product(range(3), ("a", "b")))
    for x, y in product(pool, repeat=2):
        env = (x, y)
        def ground(d, t):
            more, atom = env[t[1]] if t[0] == "var" else (0, t[0])
            return d + more, atom
        if ground(d1, tail1) == ground(d2, tail2):
            return True
    return False


def check():
    x, y, a, b = var(0), var(1), term("a"), term("b")
    cases = [t for a0 in (x, y, a, b)
             for t in (a0, term("f", a0), term("f", term("f", a0)))]
    count = 0
    for left, right in product(cases, repeat=2):
        got = unify(left, right)
        assert (got is not None) == oracle(left, right)
        if got is not None:
            assert apply(left, got) == apply(right, got)
            assert all(apply(t, got) == t for t in got.values())
        count += 1
    assert unify(term("pair", x, y), term("pair", term("f", y), a)) == {
        0: term("f", a), 1: a}
    assert unify(term("pair", x, y), term("pair", term("f", y), x)) is None
    assert unify(term("pair", a), term("pair", a, b)) is None
    assert unify(term("pair", x, x), term("pair", a, b)) is None
    return count


if __name__ == "__main__":
    print(f"checked {check()} unary pairs against ground enumeration")
    print("pair(X,Y) with pair(f(Y),a): X=f(a), Y=a")
    print("pair(X,Y) with pair(f(Y),X): no finite unifier")
