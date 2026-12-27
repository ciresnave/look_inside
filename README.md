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

In a derive macro, the input is the `syn::DeriveInput` parsed from the macro's tokens.

`new` takes the input by value and returns a `syn::Result`, an error if it is a different
kind of type (`to_compile_error()` turns that into a compile error for your macro's user). `struct S {}` has named
fields and `struct S();` unnamed ones. (The name field really is called `identifier` on
`Union` and `ident` on the others.) The `fields` of `StructWithNamedFields` and `Union` are
`fields::NamedField`; those of `StructWithUnnamedFields` are `fields::UnnamedField`. All five have `attributes`,
`visibility` and `generics`. The structs and the union have `fields` (except
`UnitStruct`), and `Enum` has `variants`, a list of `syn::Variant`.

```rust
use look_inside::structs::StructWithNamedFields;

fn main() -> syn::Result<()> {
    let input: syn::DeriveInput =
        syn::parse_str("struct MyStruct { field1: u32, field2: String }").unwrap();
    for field in StructWithNamedFields::new(input)?.fields {
        println!("{}", field.identifier);
    }
    Ok(())
}
```

A single `syn::Variant`, taken by value, can be turned into `EnumUnitVariant`,
`EnumVariantWithNamedFields`, `EnumVariantWithUnnamedFields` or
`EnumVariantWithUnitFields` (which keeps only each field's attributes), all in
`look_inside::enums`, with `new`. The first three return an error for
a variant of another shape; `EnumVariantWithUnitFields::new` accepts any variant and cannot
fail. The `fields` of the
named, unnamed and unit variant types are `fields::NamedField`, `UnnamedField` and
`UnitField`. Each type has
`identifier` and `attributes`; all but `EnumUnitVariant` have `fields`.

A field is a `fields::NamedField` (`identifier`, `field_type`, `visibility`,
`attributes`), `fields::UnnamedField` (the same without `identifier`) or
`fields::UnitField` (`attributes` only).

`field_type` is a `syn::Type`, which has no `Display`; to print one, add `quote = "1"` to your
dependencies and use `quote::quote!(#ty)`, where `ty` is a `&syn::Type`.

`fields`, `variants` and `attributes` are `Vec`s, and every `identifier` and `ident` is a
`syn::Ident`.

`Attribute`, `Field`, `Generics`, `Ident`, `Type`, `Variant` and `Visibility` are
re-exported from `syn` at the crate root, as in `use look_inside::Variant;`.

## License

[MIT](LICENSE).
