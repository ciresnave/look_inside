# look_inside

See how [`syn`](https://docs.rs/syn) parses your types, and read their parts in your own
macros.

```toml
[dependencies]
look_inside = "0.3"
syn = "3"
```

## Show the syntax tree

Add `#[derive(LookInside)]` to a struct, enum or union. **The build then fails on
purpose**, with a panic message that contains the `syn::DeriveInput` of the type. Remove
the derive once you have read it.

```rust,compile_fail
use look_inside::LookInside;

#[derive(LookInside)]
struct MyStruct {
    field1: u32,
    field2: String,
}
```

## Read a type's parts

Each structure below is built from a `syn::DeriveInput` with `new`:

| Structure | Input | Name field |
| --- | --- | --- |
| `structs::StructWithNamedFields` | `struct S { a: u8 }` | `ident` |
| `structs::StructWithUnnamedFields` | `struct S(u8);` | `ident` |
| `structs::UnitStruct` | `struct S;` | `ident` |
| `enums::Enum` | `enum E { A }` | `ident` |
| `unions::Union` | `union U { a: u8 }` | `identifier` |

`new` takes the input by value and **panics** if it is a different kind of type, so match
on `input.data` (`syn::Data`, and `syn::Fields` for a struct) first. `struct S {}` has named
fields and `struct S();` unnamed ones. (The name field really is called `identifier` on
`Union` and `ident` on the others.) The `fields` of `StructWithNamedFields` and `Union` are
`fields::NamedField`; those of `StructWithUnnamedFields` are `fields::UnnamedField`. All five have `attributes`,
`visibility` and `generics`. The structs and the union have `fields` (except
`UnitStruct`), and `Enum` has `variants`, a list of `syn::Variant`.

```rust
use look_inside::structs::StructWithNamedFields;

fn main() {
    let input: syn::DeriveInput =
        syn::parse_str("struct MyStruct { field1: u32, field2: String }").unwrap();
    for field in StructWithNamedFields::new(input).fields {
        println!("{}", field.identifier);
    }
}
```

A single `syn::Variant`, taken by value, can be turned into `EnumUnitVariant`,
`EnumVariantWithNamedFields`, `EnumVariantWithUnnamedFields` or
`EnumVariantWithUnitFields` (which keeps only each field's attributes), all in
`look_inside::enums`, with `new`. These `new` functions do not check the variant's
shape; `EnumVariantWithNamedFields::new` panics on unnamed fields. The `fields` of the
named, unnamed and unit variant types are `fields::NamedField`, `UnnamedField` and
`UnitField`. Each type has
`identifier` and `attributes`; all but `EnumUnitVariant` have `fields`.

A field is a `fields::NamedField` (`identifier`, `field_type`, `visibility`,
`attributes`), `fields::UnnamedField` (the same without `identifier`) or
`fields::UnitField` (`attributes` only).

`fields`, `variants` and `attributes` are `Vec`s, and every `identifier` and `ident` is a
`syn::Ident`.

`Attribute`, `Field`, `Generics`, `Ident`, `Type`, `Variant` and `Visibility` are
re-exported from `syn` at the crate root, as in `use look_inside::Variant;`.

## License

[MIT](LICENSE).
