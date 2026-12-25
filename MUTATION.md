# Mutation record

2026-12-25, commit `b0ff2880ac8b66b5a11c7b556642dbbf5d107671`.

- 24 tests: 18 in `tests/parsers.rs`, 1 in `tests/derive_panic.rs`, 5 doctests (from the CI
  log of that commit).
- cargo-mutants: nothing to mutate, because it skips functions named `new`, which is every
  function here (checked at `e60b9d2`; control: the same tool lists 21 mutants on `getit`).
  This is not a cargo-mutants result for this crate.
- Hand break, not cargo-mutants: 55 edits, one at a time (each field copy replaced, list
  items skipped, shape checks disabled, error messages replaced). Baseline passed.
  55 caught, 0 missed, 0 unviable.
