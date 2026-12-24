# Mutation record

2026-12-24, commit `e60b9d20fe143c679b577e3c1af8a8e02f3bca2e`.

- 18 tests (`cargo test -- --list`, counted at `49b3048`; `src` and `tests` unchanged since).
- cargo-mutants: nothing to mutate (0 listed), because it skips functions named `new`, which
  is every function here. Control: the same tool lists 21 mutants on `getit`.
  This is not a cargo-mutants result for this crate.
- Hand break, not cargo-mutants: 51 edits, one at a time (each field copy replaced, each
  `push` dropped, each `panic!` removed). Baseline passed. 50 caught, 0 missed, 1 unviable
  (`enums/mod.rs:35`, removing that `panic!` does not compile).
