# Changelog

## 0.4.0 - 2026-12-25 (allocated by pm-assist; Breaking: pre-1.0 minor bump)

In 0.2.1, `EnumUnitVariant::new` accepted a variant that has fields and dropped them, `EnumVariantWithUnnamedFields::new` accepted a named-field variant and dropped the field names, and `EnumVariantWithNamedFields::new` panicked on a tuple variant.

- `new` returns `syn::Result<Self>` and reports an error for input of the wrong kind:
  `Enum` for anything but an enum; `Union` for anything but a union;
  `StructWithNamedFields`, `StructWithUnnamedFields` and `UnitStruct` for anything but
  that kind of struct; `EnumUnitVariant`, `EnumVariantWithUnnamedFields` and
  `EnumVariantWithNamedFields` for a variant of another shape; `NamedField` for a field
  without a name.
