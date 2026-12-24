//! The structures built from a `syn::DeriveInput`.

use look_inside::enums::*;
use look_inside::fields::*;
use look_inside::structs::*;
use look_inside::unions::Union;
use syn::{parse_quote, DeriveInput, Visibility};

fn names(fields: &[NamedField]) -> Vec<String> {
    fields.iter().map(|f| f.identifier.to_string()).collect()
}

fn is_u8(ty: &syn::Type) -> bool {
    matches!(ty, syn::Type::Path(path) if path.path.is_ident("u8"))
}

#[test]
fn named_struct_keeps_every_part() {
    let parsed = StructWithNamedFields::new(parse_quote! {
        #[marker]
        pub struct S<T> { #[first] pub a: T, b: u8 }
    });
    assert_eq!(parsed.ident, "S");
    assert!(matches!(parsed.visibility, Visibility::Public(_)));
    assert_eq!(parsed.attributes.len(), 1);
    assert_eq!(parsed.generics.params.len(), 1);
    assert_eq!(names(&parsed.fields), ["a", "b"]);
    assert_eq!(parsed.fields[0].attributes.len(), 1);
    assert!(matches!(parsed.fields[0].visibility, Visibility::Public(_)));
    assert!(matches!(parsed.fields[1].visibility, Visibility::Inherited));
    assert!(is_u8(&parsed.fields[1].field_type));
}

#[test]
fn unnamed_struct_keeps_every_part() {
    let parsed = StructWithUnnamedFields::new(parse_quote! {
        #[marker]
        pub struct S<T>(#[first] pub T, u8);
    });
    assert_eq!(parsed.ident, "S");
    assert!(matches!(parsed.visibility, Visibility::Public(_)));
    assert_eq!(parsed.attributes.len(), 1);
    assert_eq!(parsed.generics.params.len(), 1);
    assert_eq!(parsed.fields.len(), 2);
    assert_eq!(parsed.fields[0].attributes.len(), 1);
    assert!(matches!(parsed.fields[0].visibility, Visibility::Public(_)));
    assert!(is_u8(&parsed.fields[1].field_type));
}

#[test]
fn unit_struct_keeps_every_part() {
    let parsed = UnitStruct::new(parse_quote! {
        #[marker]
        pub struct S<T>;
    });
    assert_eq!(parsed.ident, "S");
    assert!(matches!(parsed.visibility, Visibility::Public(_)));
    assert_eq!(parsed.attributes.len(), 1);
    assert_eq!(parsed.generics.params.len(), 1);
}

#[test]
fn enum_keeps_every_part() {
    let parsed = Enum::new(parse_quote! {
        #[marker]
        pub enum E<T> { A(T), B { x: u8 }, C }
    });
    assert_eq!(parsed.ident, "E");
    assert!(matches!(parsed.visibility, Visibility::Public(_)));
    assert_eq!(parsed.attributes.len(), 1);
    assert_eq!(parsed.generics.params.len(), 1);
    assert_eq!(parsed.variants.len(), 3);
}

fn variant(n: usize) -> syn::Variant {
    Enum::new(parse_quote! {
        enum E { #[a] A(#[f] u8, u16), #[b] B { x: u8, y: u16 }, #[c] C }
    })
    .variants
    .remove(n)
}

#[test]
fn variant_structures_keep_every_part() {
    let unnamed = EnumVariantWithUnnamedFields::new(variant(0));
    assert_eq!(unnamed.identifier, "A");
    assert_eq!(unnamed.attributes.len(), 1);
    assert_eq!(unnamed.fields.len(), 2);
    assert_eq!(unnamed.fields[0].attributes.len(), 1);

    let named = EnumVariantWithNamedFields::new(variant(1));
    assert_eq!(named.identifier, "B");
    assert_eq!(named.attributes.len(), 1);
    assert_eq!(names(&named.fields), ["x", "y"]);

    let unit_fields = EnumVariantWithUnitFields::new(variant(0));
    assert_eq!(unit_fields.identifier, "A");
    assert_eq!(unit_fields.attributes.len(), 1);
    assert_eq!(unit_fields.fields.len(), 2);
    assert_eq!(unit_fields.fields[0].attributes.len(), 1);

    let unit = EnumUnitVariant::new(variant(2));
    assert_eq!(unit.identifier, "C");
    assert_eq!(unit.attributes.len(), 1);
}

#[test]
fn union_keeps_every_part() {
    let parsed = Union::new(parse_quote! {
        #[marker]
        pub union U<T: Copy> { a: T, b: u8 }
    });
    assert_eq!(parsed.identifier, "U");
    assert!(matches!(parsed.visibility, Visibility::Public(_)));
    assert_eq!(parsed.attributes.len(), 1);
    assert_eq!(parsed.generics.params.len(), 1);
    assert_eq!(names(&parsed.fields), ["a", "b"]);
}

fn an_enum() -> DeriveInput {
    parse_quote!(
        enum E {
            A,
        }
    )
}

fn a_struct() -> DeriveInput {
    parse_quote!(
        struct S {
            a: u8,
        }
    )
}

#[test]
#[should_panic(expected = "only be used to parse enums")]
fn enum_rejects_a_struct() {
    Enum::new(a_struct());
}

#[test]
#[should_panic(expected = "Only structs may be parsed into StructWithNamedFields")]
fn named_struct_rejects_an_enum() {
    StructWithNamedFields::new(an_enum());
}

#[test]
#[should_panic(expected = "Only structs with named fields")]
fn named_struct_rejects_a_tuple_struct() {
    StructWithNamedFields::new(parse_quote!(
        struct S(u8);
    ));
}

#[test]
#[should_panic(expected = "Only structs may be parsed into StructWithUnnamedFields")]
fn unnamed_struct_rejects_an_enum() {
    StructWithUnnamedFields::new(an_enum());
}

#[test]
#[should_panic(expected = "Only structs with unnamed fields")]
fn unnamed_struct_rejects_named_fields() {
    StructWithUnnamedFields::new(a_struct());
}

#[test]
#[should_panic(expected = "Only unions may be parsed into Union")]
fn union_rejects_a_struct() {
    Union::new(a_struct());
}

#[test]
#[should_panic(expected = "NamedField has no identifier")]
fn named_field_rejects_a_tuple_field() {
    let input: DeriveInput = parse_quote!(
        struct S(u8);
    );
    let syn::Data::Struct(data) = input.data else {
        unreachable!()
    };
    let field: syn::Field = data.fields.into_iter().next().unwrap();
    NamedField::new(field);
}

#[test]
#[should_panic(expected = "Only unit structs")]
fn unit_struct_rejects_named_fields() {
    UnitStruct::new(a_struct());
}

#[test]
#[should_panic(expected = "Only unit structs")]
fn unit_struct_rejects_an_enum() {
    UnitStruct::new(an_enum());
}
