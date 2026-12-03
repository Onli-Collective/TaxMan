//! Generates auxiliary tokens for that will provide better IDE support
//! for the custom syntax in [crate::syntax].

pub mod pass;

use proc_macro2::Span;
use quote::quote;
use syn::spanned::Spanned;

use crate::fsyn::ParseStream;

/// The root module for our `use` tricks.
const DOCUMENTATION_ROOT: &[&str] = &["taxman", "__"];

/// rust-analyzer puts this identifier as a placeholder for IDE completion.
/// See: https://github.com/rust-lang/rust-analyzer/pull/18175
const RA_COMPLETEION_MARKER: &str = "raCompletionMarker";

/// A type that has a canonical path for IDE documentation/hover probes.
pub trait Documentable: Sized {
    const PATH: &'static [&'static str];
}

/// Emits a doc probe for `self` using its `Documentable::PATH`.
pub trait DocumentableExt: Sized {
    fn document<E>(self, input: ParseStream<E>) -> Self;
}

/// Emits a doc probe for any `Spanned` value with an explicit path.
pub trait DocumentableAs: Sized {
    fn document_as<E>(self, input: ParseStream<E>, path: &'static [&'static str]) -> Self;
}

/// Represents a *relative* path from the docs root module.
pub struct DocPath(pub &'static [&'static str]);

/// Attempts to parse the rust-analyzer autocomplete ident,
/// and provides the span for that ident, if it exists (or [Span::call_site]).
pub fn handle_error_with_autocomplete<E>(
    input: ParseStream<E>,
    path: &'static [&'static str],
    span: Span,
) -> Span
where
    E: From<syn::Error>,
{
    let placeholder = input
        .cursor()
        .ident()
        .map(|(ident, _)| ident)
        .filter(|_| proc_macro::is_available())
        .map(|ident| {
            if ident == RA_COMPLETEION_MARKER {
                input.parse().unwrap()
            } else {
                ident.clone()
            }
        });

    if let Some(placeholder) = placeholder {
        input.aux(DocPath(path).to_autocomplete(Some(placeholder.clone()), span));
        placeholder.span()
    } else {
        if input.is_empty() {
            input.aux(DocPath(path).to_autocomplete(None, span));
        }

        input.span()
    }
}

pub fn map_to_keyword<E>(input: ParseStream<E>, span: Span) {
    let const_ = syn::token::Const { span };
    input.aux(quote! {
        #const_ _: () = ();
    });
}

impl DocPath {
    /// Generate an absolute Rust path to this helper item.
    pub fn to_path(&self) -> syn::Path {
        syn::Path {
            leading_colon: None,
            segments: DOCUMENTATION_ROOT
                .iter()
                .chain(self.0)
                .map(|s| syn::Ident::new_raw(s, Span::call_site()))
                .map(syn::PathSegment::from)
                .collect(),
        }
    }

    /// Generate a `use ...` for this helper item.
    pub fn to_use(&self, last_span: Span) -> syn::ItemUse {
        let mut iter = DOCUMENTATION_ROOT
            .iter()
            .chain(self.0)
            .map(|s| syn::Ident::new_raw(s, Span::call_site().resolved_at(last_span)))
            .rev();

        let mut ident = iter
            .next()
            .expect("documentation path to have at least one segment");

        ident.set_span(last_span);

        let tree = iter.fold(syn::UseTree::Name(syn::UseName { ident }), |tree, ident| {
            syn::UseTree::Path(syn::UsePath {
                ident,
                colon2_token: syn::token::PathSep {
                    spans: [Span::call_site().resolved_at(last_span); 2],
                },
                tree: Box::new(tree),
            })
        });

        syn::ItemUse {
            attrs: Default::default(),
            vis: syn::Visibility::Inherited,
            use_token: Default::default(),
            leading_colon: Default::default(),
            tree,
            semi_token: Default::default(),
        }
    }

    /// Use this helper mod's path as a namespace for autocomplete, handling rust-analyzer's weird
    /// mechanism.
    pub fn to_autocomplete(&self, placeholder: Option<syn::Ident>, span: Span) -> syn::ItemUse {
        let iter = DOCUMENTATION_ROOT
            .iter()
            .chain(self.0)
            .map(|s| syn::Ident::new(s, span))
            .rev();

        let tree = iter.fold(
            {
                if let Some(ident) = placeholder {
                    syn::UseTree::Name(syn::UseName { ident })
                } else {
                    syn::UseTree::Glob(syn::UseGlob {
                        star_token: syn::token::Star { spans: [span] },
                    })
                }
            },
            |tree, ident| {
                syn::UseTree::Path(syn::UsePath {
                    ident,
                    colon2_token: syn::token::PathSep { spans: [span; 2] },
                    tree: Box::new(tree),
                })
            },
        );

        syn::ItemUse {
            attrs: Vec::new(),
            vis: syn::Visibility::Inherited,
            use_token: syn::token::Use { span },
            leading_colon: None,
            tree,
            semi_token: syn::token::Semi { spans: [span] },
        }
    }
}

impl<D: Documentable + Spanned> DocumentableExt for D {
    fn document<E>(self, input: ParseStream<E>) -> Self {
        input.aux(DocPath(D::PATH).to_use(self.span()));
        self
    }
}

impl<D: DocumentableExt> DocumentableExt for Option<D> {
    fn document<E>(self, input: ParseStream<E>) -> Self {
        self.map(|inner| inner.document(input))
    }
}

impl<T: Spanned> DocumentableAs for T {
    fn document_as<E>(self, input: ParseStream<E>, path: &'static [&'static str]) -> Self {
        input.aux(DocPath(path).to_use(self.span()));
        self
    }
}
