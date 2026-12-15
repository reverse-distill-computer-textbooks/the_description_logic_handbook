//! Evaluate ALC terms in a finite interpretation, not general satisfiability.
use std::collections::{BTreeMap, BTreeSet};

type Set = BTreeSet<usize>;
struct Model {
    size: usize,
    atoms: BTreeMap<&'static str, Set>,
    roles: BTreeMap<&'static str, Vec<(usize, usize)>>,
}

enum Term {
    Atom(&'static str),
    Not(Box<Term>),
    And(Box<Term>, Box<Term>),
    Or(Box<Term>, Box<Term>),
    SomeRole(&'static str, Box<Term>),
    AllRole(&'static str, Box<Term>),
}

use Term::*;

fn extension(term: &Term, model: &Model) -> Set {
    match term {
        Atom(a) => model.atoms.get(a).cloned().unwrap_or_default(),
        Not(child) => {
            let target = extension(child, model);
            (0..model.size).filter(|x| !target.contains(x)).collect()
        },
        And(l, r) => &extension(l, model) & &extension(r, model),
        Or(l, r) => &extension(l, model) | &extension(r, model),
        SomeRole(role, child) => {
            let target = extension(child, model);
            model.roles.get(role).into_iter().flatten()
                .filter_map(|(x, y)| target.contains(y).then_some(*x)).collect()
        },
        AllRole(role, child) => {
            let target = extension(child, model);
            let bad: Set = model.roles.get(role).into_iter().flatten()
                .filter_map(|(x, y)| (!target.contains(y)).then_some(*x)).collect();
            (0..model.size).filter(|x| !bad.contains(x)).collect()
        },
    }
}

fn query_terms() -> [Term; 5] {
    let a = || Box::new(Atom("A"));
    let not_a = || Box::new(Not(a()));
    [SomeRole("r", a()), AllRole("r", a()),
     Not(Box::new(SomeRole("r", not_a()))), And(a(), not_a()), Or(a(), not_a())]
}

fn main() {
    let model = Model { size: 3, atoms: BTreeMap::from([("A", Set::from([1]))]),
                        roles: BTreeMap::from([("r", vec![(0, 1), (0, 2)])]) };
    let [some, all, dual, contradiction, excluded_middle] = query_terms();
    let result = |t: &Term| extension(t, &model);
    assert_eq!(result(&all), result(&dual));
    assert!(result(&contradiction).is_empty());
    assert_eq!(result(&excluded_middle).len(), 3);
    println!("some r.A = {:?}", result(&some).into_iter().collect::<Vec<_>>());
    println!("all r.A = {:?}", result(&all).into_iter().collect::<Vec<_>>());
}

#[test]
fn exhaustive_duality_and_successors() {
    let [some, all, dual, contradiction, excluded_middle] = query_terms();
    for mask in 0..512 {
        let edges: Vec<_> = (0..9).filter(|i| mask & (1 << i) != 0)
            .map(|i| (i / 3, i % 3)).collect();
        for av in 0..8 {
            let a: Set = (0..3).filter(|i| av & (1 << i) != 0).collect();
            let model = Model { size: 3, atoms: BTreeMap::from([("A", a.clone())]),
                                roles: BTreeMap::from([("r", edges.clone())]) };
            let result = |t: &Term| extension(t, &model);
            assert_eq!(result(&all), result(&dual));
            assert!(result(&contradiction).is_empty());
            assert_eq!(result(&excluded_middle), Set::from([0, 1, 2]));
            for x in 0..3 {
                let succ = || edges.iter().filter(|e| e.0 == x);
                assert_eq!(result(&some).contains(&x), succ().any(|e| a.contains(&e.1)));
                assert_eq!(result(&all).contains(&x), succ().all(|e| a.contains(&e.1)));
            }
        }
    }
}
