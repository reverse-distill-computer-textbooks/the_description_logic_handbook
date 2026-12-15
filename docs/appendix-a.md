# Appendix A. A reader's notation reference
Use a tiny relational interpretation to debug formulas before relying on a reasoner.

## A.1 Read concepts, roles, and individuals as different objects

An interpretation ℐ has a nonempty domain Δ. It maps a concept to a subset of Δ, a role to a binary relation on Δ, and an individual name to one element. If Δ = {u,v}, Ticket^ℐ = {u}, and issuedTo^ℐ = {(u,v)}, Ticket(u) follows in this interpretation when the name u denotes u; issuedTo has ordered pairs, not a set of targets.

## A.2 Core constructor semantics by example

With Δ = {u,v}, r = {(u,v)}, and Blue = {v}, ∃r.Blue holds only at u, while ∀r.Blue holds at both. At u, its only successor is blue. At v, there are no r-successors, hence none that violate the condition. Concept negation complements a set relative to Δ; it does not mean “not listed in the input.”

## A.3 Additional constructors change what you can say

An inverse role reverses pairs; with r = {(u,v)}, r⁻ contains (v,u). Qualified restrictions count distinct successors in a given concept, so two names for the same blue successor do not establish ≥2 r.Blue. A nominal {a} denotes the singleton holding the interpretation of a; it is not a fresh unnamed object each time it appears.

## A.4 Decoding language names by looking up constructors

Fragment names summarize available features rather than specify an algorithm. Read ALC as a standard concept language with full complement and quantified role restrictions; the I suffix in ALCI marks inverse roles. The distinction between N (unqualified counting) and Q (qualified counting) is not cosmetic: ≥2 r.⊤ counts all r-successors, while ≥2 r.Blue counts only blue ones. Check the actual constructor table, particularly when papers use different conventions.

## Questions and answers

**Q:** Does ∀r.⊥ require at least one r-successor?

**A:** No. It requires that no r-successor exists, since none can belong to the empty concept.
