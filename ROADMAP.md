# look_inside roadmap

1. Move to look_inside_derive 0.2 once it is on crates.io.
2. `UnitStruct::new` documents a panic for non-unit input but never panics.
3. `new` constructors panic on the wrong kind of input; return a `Result` instead.
4. No unit tests for the enum, field, struct and union parsers.
