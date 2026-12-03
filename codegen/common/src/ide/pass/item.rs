//! IDE hints for [syntax::Item].

use proc_macro2::Span;
use syn::{
    Token,
    punctuated::{Pair, Punctuated},
    visit_mut::VisitMut,
};

use crate::{
    ide,
    syntax::{
        self,
        schema::{self, KindEnum, KindStruct, KindType, Renaming},
    },
};

/// Quick and dirty method to allow for attributes within verbs (except [delete](schema::AttributeVerb::Delete))
/// to be put in source code. This allows for any extra IDE stuff within those macros to also be visible to the user.
fn process_attrs<'a>(
    attrs: impl IntoIterator<Item = &'a schema::Attribute>,
) -> Vec<syn::Attribute> {
    let mut attrs = attrs
        .into_iter()
        // TODO: Decide if delete(...) attrs should also be inserted... later
        .filter(|a| !matches!(a.verb, schema::AttributeVerb::Delete(_)))
        .collect::<Vec<_>>();

    // Sort to canonical order (-ish), though this technically doesn't do anything...
    attrs.sort_by_cached_key(|a| a.verb);

    attrs
        .into_iter()
        .flat_map(|a| {
            a.groups.iter().map(|meta| syn::Attribute {
                pound_token: Default::default(),
                style: syn::AttrStyle::Outer,
                bracket_token: a.bracket_token,
                meta: meta.clone(),
            })
        })
        .collect::<Vec<_>>()
}

/// Generate an ident using either the user-provided override,
/// or a default.
fn naming(renaming: &Option<schema::Renaming>, default: &str) -> syn::Ident {
    match renaming {
        Some(Renaming {
            name: schema::Name::Ident(name),
            ..
        }) => name.clone(),
        _ => syn::Ident::new(default, Span::call_site()),
    }
}

/// Generate a [syn::Field] preview,
/// adding placeholder field names to allow types to be previewed.
fn field(
    index: usize,
    schema::Field {
        attrs,
        renaming,
        colon_token,
        ty,
        ..
    }: &schema::Field,
) -> syn::Field {
    syn::Field {
        attrs: process_attrs(attrs),
        vis: syn::Visibility::Inherited,
        modifiers: Default::default(),
        ident: colon_token.map(|_| naming(renaming, &format!("_{index}"))),
        colon_token: *colon_token,
        ty: field_type(&ty.ty).clone(),
        default: None,
    }
}

/// Process multiple fields, mapping delimiters `()` and `{}` to the right place.
fn process_fields(fields: &schema::Fields) -> syn::Fields {
    match fields {
        schema::Fields::Unnamed(fs) => syn::Fields::Unnamed(syn::FieldsUnnamed {
            paren_token: fs.paren_token,
            unnamed: map_fields(fs.fields.pairs()),
        }),
        schema::Fields::Named(fs) => syn::Fields::Named(syn::FieldsNamed {
            brace_token: fs.brace_token,
            named: map_fields(fs.fields.pairs()),
        }),
        schema::Fields::Unit => syn::Fields::Unit,
    }
}

/// Perform [field] on each field.
fn map_fields<'a>(
    fields: impl IntoIterator<Item = Pair<&'a schema::Field, &'a Token![,]>>,
) -> Punctuated<syn::Field, Token![,]> {
    Punctuated::from_iter(fields.into_iter().enumerate().map(|(i, p)| match p {
        Pair::Punctuated(f, p) => Pair::Punctuated(field(i, f), *p),
        Pair::End(f) => Pair::End(field(i, f)),
    }))
}

/// Generate an enum [syn::Variant] for user preview.
fn variant(
    index: usize,
    schema::Variant {
        attrs,
        renaming,
        fields,
        ..
    }: &schema::Variant,
) -> syn::Variant {
    let ident = naming(renaming, &format!("_{index}"));
    syn::Variant {
        attrs: process_attrs(attrs),
        ident,
        fields: process_fields(fields),
        discriminant: None,
    }
}

const ORIGINAL_TYPE: ide::DocPath = ide::DocPath(&["OriginalType"]);

struct Replacer;

impl syn::visit_mut::VisitMut for Replacer {
    fn visit_type_mut(&mut self, ty: &mut syn::Type) {
        let (span, attrs) = match ty {
            syn::Type::Infer(syn::TypeInfer {
                underscore_token,
                attrs,
            }) => (underscore_token.span, std::mem::take(attrs)),
            ty => return syn::visit_mut::visit_type_mut(self, ty),
        };

        let ty @ syn::Type::Infer(_) = ty else {
            unimplemented!("Just asserted this!")
        };

        *ty = syn::Type::Path(syn::TypePath {
            attrs,
            qself: None,
            path: {
                let mut p = ORIGINAL_TYPE.to_path();
                p.segments.last_mut().unwrap().ident.set_span(span);
                p
            },
        })
    }
}

fn field_type(ty: &syn::Type) -> syn::Type {
    let mut ty = ty.clone();
    Replacer.visit_type_mut(&mut ty);
    ty
}

/// Generate a [syn::ItemStruct] for user preview.
pub fn schema(input: syntax::ParseStream, item: &syntax::ItemSchema) {
    let syntax::ItemSchema {
        attrs,
        renaming,
        patch,
        ..
    } = item;
    let attrs = process_attrs(attrs);

    let ident = naming(renaming, "_Anonymous");

    let item = match patch {
        schema::Kind::Struct(KindStruct {
            struct_token,
            fields,
            semi_token,
        }) => syn::Item::Struct(syn::ItemStruct {
            attrs,
            vis: syn::Visibility::Inherited,
            struct_token: *struct_token,
            ident,
            generics: syn::Generics::default(),
            fields: process_fields(fields),
            semi_token: *semi_token,
        }),
        schema::Kind::Enum(KindEnum {
            enum_token,
            brace_token,
            variants,
        }) => syn::Item::Enum(syn::ItemEnum {
            attrs,
            vis: syn::Visibility::Inherited,
            enum_token: *enum_token,
            ident,
            generics: syn::Generics::default(),
            brace_token: *brace_token,
            variants: Punctuated::from_iter(variants.pairs().enumerate().map(|(i, p)| match p {
                Pair::Punctuated(v, p) => Pair::Punctuated(variant(i, v), *p),
                Pair::End(v) => Pair::End(variant(i, v)),
            })),
        }),
        schema::Kind::Type(KindType {
            type_token,
            ty,
            semi_token,
            ..
        }) => syn::Item::Type(syn::ItemType {
            attrs,
            vis: syn::Visibility::Inherited,
            modifiers: Default::default(),
            type_token: *type_token,
            ident,
            generics: syn::Generics::default(),
            eq_token: Default::default(),
            ty: Box::new(field_type(&ty.ty)),
            semi_token: *semi_token,
            where_clause_placement: syn::WhereClausePlacement::Late,
        }),
    };

    input.aux(item);
}
