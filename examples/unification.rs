//! Finite syntactic unification; all symbols are local classroom examples.
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Term { Var(usize), Fun(&'static str, Vec<Term>) }
use Term::{Fun, Var};
type Env = BTreeMap<usize, Term>;

fn f(symbol: &'static str, args: Vec<Term>) -> Term { Fun(symbol, args) }

fn apply(t: &Term, env: &Env) -> Term {
    match t {
        Var(i) => env.get(i).map_or_else(|| t.clone(), |v| apply(v, env)),
        Fun(s, args) => f(s, args.iter().map(|a| apply(a, env)).collect()),
    }
}

fn occurs(i: usize, t: &Term) -> bool {
    match t {
        Var(j) => i == *j,
        Fun(_, args) => args.iter().any(|v| occurs(i, v)),
    }
}

fn unify(left: &Term, right: &Term) -> Option<Env> {
    let mut env = Env::new();
    let mut pending = vec![(left.clone(), right.clone())];
    while let Some((a, b)) = pending.pop() {
        let (a, b) = (apply(&a, &env), apply(&b, &env));
        if a == b { continue; }
        match (a, b) {
            (Var(i), t) | (t, Var(i)) => {
                if occurs(i, &t) { return None; }
                env.insert(i, t);
            }
            (Fun(s, a), Fun(t, b)) if s == t && a.len() == b.len() => {
                pending.extend(a.into_iter().zip(b));
            }
            _ => return None,
        }
    }
    Some(env.iter().map(|(i,t)| (*i, apply(t, &env))).collect())
}

fn shape(mut t: &Term) -> (usize, &Term) {
    let mut depth = 0;
    while let Fun("f", args) = t {
        depth += 1;
        t = &args[0];
    }
    (depth, t)
}

fn oracle(left: &Term, right: &Term) -> bool {
    fn ground((d, t): (usize, &Term), env: [(usize, &'static str); 2])
        -> (usize, &'static str)
    {
        match t {
            Var(i) => (d + env[*i].0, env[*i].1),
            Fun(s, _) => (d, s),
        }
    }
    let pool = [(0,"a"),(0,"b"),(1,"a"),(1,"b"),(2,"a"),(2,"b")];
    for x in pool { for y in pool {
        if ground(shape(left), [x,y]) == ground(shape(right), [x,y]) { return true; }
    }}
    false
}

fn check() -> usize {
    let (x,y,a,b) = (Var(0),Var(1),f("a",vec![]),f("b",vec![]));
    let cases: Vec<_> = [x.clone(),y.clone(),a.clone(),b.clone()].into_iter()
        .flat_map(|t| [t.clone(),f("f",vec![t.clone()]),f("f",vec![f("f",vec![t])])])
        .collect();
    let mut count = 0;
    for l in &cases { for r in &cases {
        let got = unify(l,r);
        assert_eq!(got.is_some(),oracle(l,r));
        if let Some(env) = got {
            assert_eq!(apply(l,&env),apply(r,&env));
            assert!(env.values().all(|t| apply(t,&env) == *t));
        }
        count += 1;
    }}
    let left = f("pair",vec![x.clone(),y.clone()]);
    let right = f("pair",vec![f("f",vec![y.clone()]),a.clone()]);
    let expected = Env::from([(0,f("f",vec![a.clone()])),(1,a.clone())]);
    assert_eq!(unify(&left,&right),Some(expected));
    let cyclic = f("pair",vec![f("f",vec![y]),x.clone()]);
    assert_eq!(unify(&left,&cyclic),None);
    assert_eq!(unify(&f("pair",vec![a.clone()]),&f("pair",vec![a.clone(),b.clone()])),None);
    assert_eq!(unify(&f("pair",vec![x.clone(),x]),&f("pair",vec![a,b])),None);
    count
}

fn main() {
    println!("checked {} unary pairs against ground enumeration", check());
    println!("pair(X,Y) with pair(f(Y),a): X=f(a), Y=a");
    println!("pair(X,Y) with pair(f(Y),X): no finite unifier");
}

#[test]
fn verified_finite_terms() { assert_eq!(check(),144); }
