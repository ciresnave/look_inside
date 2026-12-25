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

/// Compiles and runs the README examples.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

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

/// The derive stops the build on an enum too.
///
/// ```compile_fail
/// #[derive(look_inside::LookInside)]
/// enum E {
///     A,
/// }
/// ```
#[cfg(doctest)]
struct DeriveOnEnumFails;

/// And on a union.
///
/// ```compile_fail
/// #[derive(look_inside::LookInside)]
/// union U {
///     a: u8,
/// }
/// ```
#[cfg(doctest)]
struct DeriveOnUnionFails;
