# Cross-chapter review

## From a formula to a question

**Exercise.** A box qualifies as a sealed sample kit if it has at least one insert and every insert is sterile. Does asserting that all its inserts are sterile classify a box as a sealed sample kit?

**Answer.** No. The all-inserts constraint is true in a model with no insert edges. Add an existential restriction to force a witness, plus an equivalence if the classification is meant to follow in both directions. A one-way necessary condition cannot classify an individual on its own. See [basic reasoning](02.md) and [concept definitions](10.md).

## Expressivity versus control

**Exercise.** A working ontology starts to time out after adding disjunction, equality-producing counts, and inverse roles. Which change is necessarily to blame?

**Answer.** No single change follows from the timing observation. Reproduce the workload with each constructor family isolated, record candidate pairs, branching and merges, then test combinations. Schema axioms and interaction effects may dominate the raw concept size. See [complexity](03.md), [expressive logics](05.md), and [engine tuning](09.md).

## Entailment versus validation

**Exercise.** A library record has no named creator. Can open-world reasoning certify that the record lacks a creator?

**Answer.** Not just from absence. A compatible interpretation can include an unnamed creator. Revision workflows can flag a missing named creator independently of logical entailment, using an explicit record-completeness policy. See [library metadata](14.md) and [data integration](16.md).

## Explain a rejection without guessing

For a configuration report, first state whether the rejected option is entailed impossible, merely not found by the search budget, or prohibited by a policy outside the ontology. Then attach one reproducible conflict or counterexample. These three outcomes need different fixes.
