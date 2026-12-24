# README claims and tests

Audit of 2026-12-24: each run-time sentence in `README.md` needs a test that fails if it is false.

- Claims audited: 17; 6 had no test.
- Sentences removed or folded away as unpinnable: 1.
- Claims now: 16; tested 16; untested 0.

## Known-bad check of the new tests

The `new` functions now return errors instead of panicking. The `_rejects_` rows were broken
while they still panicked; the two variant rows were broken after the change.

One hand break at a time (not cargo-mutants): did the named test fail?

| Test | Failed | Break |
| --- | --- | --- |
| `the_panic_message_holds_the_syntax_tree` | yes | derive not re-exported |
| `named_struct_keeps_every_part` | yes | field copy or panic removed, src/fields/mod.rs:77 |
| `unnamed_struct_keeps_every_part` | yes | field copy or panic removed, src/fields/mod.rs:47 |
| `unit_struct_keeps_every_part` | yes | field copy or panic removed, src/structs/mod.rs:113 |
| `enum_keeps_every_part` | yes | field copy or panic removed, src/enums/mod.rs:38 |
| `variant_structures_keep_every_part` | yes | field copy or panic removed, src/enums/mod.rs:62 |
| `union_keeps_every_part` | yes | field copy or panic removed, src/unions/mod.rs:33 |
| `enum_rejects_a_struct` | yes | Enum::new accepts a struct |
| `named_struct_rejects_an_enum` | yes | field copy or panic removed, src/structs/mod.rs:33 |
| `named_struct_rejects_a_tuple_struct` | yes | field copy or panic removed, src/structs/mod.rs:30 |
| `unnamed_struct_rejects_an_enum` | yes | field copy or panic removed, src/structs/mod.rs:78 |
| `unnamed_struct_rejects_named_fields` | yes | field copy or panic removed, src/structs/mod.rs:73 |
| `union_rejects_a_struct` | yes | field copy or panic removed, src/unions/mod.rs:30 |
| `named_field_rejects_a_tuple_field` | yes | unnamed field gets a made-up name |
| `unit_struct_rejects_named_fields` | yes | field copy or panic removed, src/structs/mod.rs:110 |
| `unit_struct_rejects_an_enum` | yes | field copy or panic removed, src/structs/mod.rs:110 |
| `braces_are_named_fields_and_parentheses_unnamed_fields` | yes | empty braces rejected |
| `a_variant_new_checks_the_shape` | yes | unit variant check removed |
| `a_named_variant_new_rejects_unnamed_fields` | yes | error text changed |

The two doctests that the derive fails on an enum and on a union: yes. Break: a scratch copy of
the published `look_inside_derive` 0.1.0 whose derive emits nothing, patched into a scratch clone
(never committed); both doctests failed.
