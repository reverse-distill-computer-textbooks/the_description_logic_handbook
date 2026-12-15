# Run the labs

From the repo root, with Python 3 and stable Rust:

```sh
python3 examples/python/fl0.py --test
rustc --edition=2021 -D warnings --test examples/rust/fl0.rs -o /tmp/dlh-fl0-test
/tmp/dlh-fl0-test
rustc --edition=2021 -D warnings examples/rust/fl0.rs -o /tmp/dlh-fl0
python3 examples/python/fl0.py
/tmp/dlh-fl0
python3 examples/python/alc.py --test
rustc --edition=2021 -D warnings --test examples/rust/alc.rs -o /tmp/dlh-alc-test
/tmp/dlh-alc-test
rustc --edition=2021 -D warnings examples/rust/alc.rs -o /tmp/dlh-alc
python3 examples/python/alc.py
/tmp/dlh-alc
```

FL0 finds witnesses for failed subsumption in a fragment without axioms. ALC tests truth in a given finite relational model. Failure to find a witness in a finite test sample is not a proof of entailment. Reversing a two-edge path is not a semantics-preserving rewrite.
