//! FL0: conjunction and universal restrictions, with no terminology axioms.
use std::collections::BTreeSet;

type Rel = (usize, &'static str, usize);
type NF = BTreeSet<(Vec<&'static str>, &'static str)>;
type Model = (Vec<BTreeSet<&'static str>>, Vec<Rel>);

enum Term {
    Atom(&'static str),
    And(Vec<Term>),
    All(&'static str, Box<Term>),
}

use Term::{All, And, Atom};

fn only(r: &'static str, t: Term) -> Term {
    All(r, Box::new(t))
}

fn normal(t: &Term) -> NF {
    match t {
        Atom(a) => BTreeSet::from([(vec![], *a)]),
        And(ts) => ts.iter().flat_map(normal).collect(),
        All(r, child) => normal(child).into_iter().map(|(mut p, a)| {
            p.insert(0, *r);
            (p, a)
        }).collect(),
    }
}

fn holds(t: &Term, node: usize, model: &Model) -> bool {
    match t {
        Atom(a) => model.0[node].contains(a),
        And(ts) => ts.iter().all(|t| holds(t, node, model)),
        All(r, child) => model.1.iter().filter(|e| e.0 == node && e.1 == *r)
            .all(|e| holds(child, e.2, model)),
    }
}

fn countermodel(left: &Term, right: &Term) -> Option<Model> {
    let (a, b) = (normal(left), normal(right));
    let (path, omitted) = b.difference(&a).next()?;
    let atoms: BTreeSet<_> = a.union(&b).map(|(_, name)| *name).collect();
    let mut labels = vec![atoms; path.len() + 1];
    labels[path.len()].remove(omitted);
    let edges = path.iter().enumerate().map(|(i, r)| (i, *r, i + 1)).collect();
    Some((labels, edges))
}

fn obligations() -> Vec<Term> {
    vec![Atom("A"), Atom("B"), only("r", Atom("A")), only("s", Atom("B")),
         only("r", only("s", Atom("A"))), only("s", only("r", Atom("A")))]
}

fn main() {
    let forms = obligations();
    let model = countermodel(&forms[4], &forms[5]).unwrap();
    assert!(holds(&forms[4], 0, &model) && !holds(&forms[5], 0, &model));
    // The empty And is top; adding it to a conjunction changes nothing.
    assert!(countermodel(&And(vec![And(vec![]), Atom("A")]), &Atom("A")).is_none());
    println!("Neither r.s.A nor s.r.A entails the other");
    println!("Countermodel domain size: {}", model.0.len());
    println!("Universal restriction on empty relation: {}",
             holds(&forms[2], 0, &(vec![BTreeSet::new()], vec![])));
}

#[test]
fn exhaustive_witnesses() {
    let forms: Vec<_> = (0..64).map(|mask| And(obligations().into_iter().enumerate()
        .filter_map(|(i, t)| (mask & (1 << i) != 0).then_some(t)).collect())).collect();
    let mut negative = 0;
    for left in &forms {
        for right in &forms {
            if let Some(model) = countermodel(left, right) {
                negative += 1;
                assert!(holds(left, 0, &model));
                assert!(!holds(right, 0, &model));
            }
        }
    }
    assert_eq!(negative, 3367);
    let terms = obligations();
    assert!(holds(&terms[2], 0, &(vec![BTreeSet::new()], vec![])));
    assert!(countermodel(&terms[4], &terms[5]).is_some());
    assert_eq!(normal(&only("r", And(vec![Atom("A"), Atom("B")]))),
               normal(&And(vec![only("r", Atom("A")), only("r", Atom("B"))])));
}
