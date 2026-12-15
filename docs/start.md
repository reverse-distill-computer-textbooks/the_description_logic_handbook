# Start here

Description logics let you ask which conclusions follow in every interpretation, rather than merely matching what was entered into a catalog. A universal role restriction can hold at an object with no successors; an existential restriction cannot. This difference shapes classification, configuration, and query design.

[Chapter index](../CHAPTERS.md) · [First-edition contents](https://assets.cambridge.org/052178/1760/frontmatter/0521781760_frontmatter.pdf#page=4) · [Cross-chapter review](review.md)

![An empty slot relation versus a slot with an unpowered successor](../diagrams/model-scope.svg)

## FL0 normal form lab

Normalize conjunctions and value restrictions into ordered role paths. A missing requirement yields a small relational countermodel. No TBox axioms or existential restrictions are included. [Python](../examples/python/fl0.py) · [Rust](../examples/rust/fl0.rs)

## ALC evaluation lab

Evaluate Boolean constructors and role restrictions in a supplied finite interpretation. This is not a complete satisfiability procedure. [Python](../examples/python/alc.py) · [Rust](../examples/rust/alc.rs)

[Run the labs](../labs/README.md). Start with [basic semantics](02.md), compare [engine design](09.md), and then see [conceptual modeling](10.md).
