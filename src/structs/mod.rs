use crate::{fields::*, *};

/// Struct to represent a struct with named fields
pub struct StructWithNamedFields {
    /// Vector of attributes
    pub attributes: Vec<Attribute>,
    /// Visibility of struct  
    pub visibility: Visibility,
    /// Identifier of struct
    pub ident: Ident,
    /// Generic parameters of struct
    pub generics: Generics,
    /// Vector of named fields  
    pub fields: Vec<NamedField>,
}

impl StructWithNamedFields {
    /// Creates a new StructWithNamedFields from a syn::DeriveInput
    ///
    /// # Errors
    /// Returns an error if the input is not a struct with named fields
    pub fn new(input: syn::DeriveInput) -> syn::Result<Self> {
        let syn::Data::Struct(data) = input.data else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Only structs may be parsed into StructWithNamedFields",
            ));
        };
        let syn::Fields::Named(fields) = data.fields else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Only structs with named fields may be parsed into StructWithNamedFields",
            ));
        };
        let fields = fields
            .named
            .into_iter()
            .map(NamedField::new)
            .collect::<syn::Result<_>>()?;
        Ok(Self {
            attributes: input.attrs,
            visibility: input.vis,
            ident: input.ident,
            generics: input.generics,
            fields,
        })
    }
}

/// Struct to represent a struct with unnamed fields
pub struct StructWithUnnamedFields {
    /// Vector of attributes
    pub attributes: Vec<Attribute>,
    /// Visibility of struct
    pub visibility: Visibility,
    /// Identifier of struct
    pub ident: Ident,
    /// Generic parameters of struct
    pub generics: Generics,
    /// Vector of unnamed fields
    pub fields: Vec<UnnamedField>,
}

impl StructWithUnnamedFields {
    /// Creates a new StructWithUnnamedFields from a syn::DeriveInput
    ///
    /// # Errors
    /// Returns an error if the input is not a struct with unnamed fields
    pub fn new(input: syn::DeriveInput) -> syn::Result<Self> {
        let syn::Data::Struct(data) = input.data else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Only structs may be parsed into StructWithUnnamedFields",
            ));
        };
        let syn::Fields::Unnamed(fields) = data.fields else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Only structs with unnamed fields may be parsed into StructWithUnnamedFields",
            ));
        };
        let fields = fields.unnamed.into_iter().map(UnnamedField::new).collect();
        Ok(Self {
            attributes: input.attrs,
            visibility: input.vis,
            ident: input.ident,
            generics: input.generics,
            fields,
        })
    }
}

/// Struct to represent a unit struct
pub struct UnitStruct {
    /// Vector of attributes
    pub attributes: Vec<Attribute>,
    /// Visibility of struct
    pub visibility: Visibility,
    /// Identifier of struct
    pub ident: Ident,
    /// Generic parameters of struct
    pub generics: Generics,
}

impl UnitStruct {
    /// Creates a new UnitStruct from a syn::DeriveInput
    ///
    /// # Errors
    /// Returns an error if the input is not a unit struct
    pub fn new(input: syn::DeriveInput) -> syn::Result<Self> {
        if !matches!(&input.data, syn::Data::Struct(data) if matches!(data.fields, syn::Fields::Unit))
        {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Only unit structs may be parsed into UnitStruct",
            ));
        }
        Ok(Self {
            attributes: input.attrs,
            visibility: input.vis,
            ident: input.ident,
            generics: input.generics,
        })
    }
}
