use crate::{fields::*, *};

/// Represents a Rust union definition.
pub struct Union {
    /// The attributes applied to the union.
    pub attributes: Vec<Attribute>,
    /// The visibility of the union, e.g. `pub`.
    pub visibility: Visibility,
    /// The identifier name of the union.
    pub identifier: Ident,
    /// The generic parameters of the union, if any.
    pub generics: Generics,
    /// The named fields belonging to the union.
    pub fields: Vec<NamedField>,
}

impl Union {
    /// Creates a new Union from a DeriveInput.
    ///
    /// Parses the input, extracting fields if it is a union.
    ///
    /// # Errors
    /// Returns an error if the input is not a union.
    pub fn new(input: DeriveInput) -> syn::Result<Self> {
        let syn::Data::Union(data) = input.data else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Only unions may be parsed into Union",
            ));
        };
        let fields = data
            .fields
            .named
            .into_iter()
            .map(NamedField::new)
            .collect::<syn::Result<_>>()?;
        Ok(Self {
            attributes: input.attrs,
            visibility: input.vis,
            identifier: input.ident,
            generics: input.generics,
            fields,
        })
    }
}
