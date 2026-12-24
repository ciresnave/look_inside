//! `LookInside` is a derive macro that shows how `syn` sees a type: adding
//! `#[derive(LookInside)]` stops the build with the parsed syntax tree in the
//! panic message.
//!
//! ```compile_fail
//! use look_inside::LookInside;
//!
//! #[derive(LookInside)]
//! struct MyStruct {
//!     field1: u32,
//!     field2: String,
//! }
//!
//! #[derive(LookInside)]
//! enum MyTypes {
//!     A(i32),
//!     B(String),
//!     C { x: i32, y: i32 },
//!     D,
//! }
//! ```
//!
//! The crate also turns a `syn::DeriveInput` into simpler structures for use in
//! your own macros:
//!
//! - [`enums`] - enum types.
//! - [`fields`] - struct fields.
//! - [`structs`] - struct types.
//! - [`unions`] - union types.
//!
//! `Ident`, `Type` and the other types in these structures are re-exported from `syn`.

/// Compiles the README example that uses the library.
#[cfg(doctest)]
pub mod readme {
    /// ```
    /// use look_inside::structs::StructWithNamedFields;
    ///
    /// let input: syn::DeriveInput =
    ///     syn::parse_str("struct MyStruct { field1: u32, field2: String }").unwrap();
    /// let names: Vec<String> = StructWithNamedFields::new(input)
    ///     .fields
    ///     .iter()
    ///     .map(|field| field.identifier.to_string())
    ///     .collect();
    /// assert_eq!(names, ["field1", "field2"]);
    /// ```
    pub struct Example;
}

/// Provides the `LookInside` custom derive macro.
pub use look_inside_derive::LookInside;
use syn::DeriveInput;
pub use syn::{Attribute, Field, Generics, Ident, Type, Variant, Visibility};

/// Provides functionality for enum types.
pub mod enums;
/// Provides functionality for fields.  
pub mod fields;
/// Provides functionality for struct types.
pub mod structs;
/// Provides functionality for union types.
pub mod unions;
