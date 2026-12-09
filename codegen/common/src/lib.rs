//! The common crate which contains the syntax and parsing logic for the `patch!` macro.
//!
//! See:
//! - [fsyn] for the wrapper over [syn] which allows for extra emitted info to be friendly to IDEs, and multiple/recoverable errors.
//! - [ide] for IDE-specific span tricks.
//! - [syntax] for the syntax itself.

use quote::ToTokens as _;

use crate::fsyn::{Parse as _, Parser as _, Spanned};

extern crate proc_macro;

pub mod fsyn;
pub mod ide;
pub mod syntax;

/// Implementation for the `patch!` macro
pub fn patch(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let res = fsyn::repeatedly(syntax::Item::parse)
        .parse(input)
        .into_result();

    match res {
        Ok((_, aux)) => aux.into_token_stream().into(),
        Err((errs, aux)) => {
            let mut tokens = aux.into_token_stream();
            for err in errs {
                let span = err.span();
                let syn_err = match err {
                    syntax::Error::Syn(error) => error,
                    syntax::Error::ExpectedName(_) => {
                        syn::Error::new(span, "Expected either identifier here or question `?`")
                    }
                    syntax::Error::ExpectedPat(_) => syn::Error::new(
                        span,
                        "Expected either a schema id (string literal), or a path `[\"/path/here/{id}\"]`",
                    ),
                    syntax::Error::ExpectedKind(_) => {
                        syn::Error::new(span, "Expected `struct`, `enum`, or `type` keyword")
                    }
                    syntax::Error::ExpectedField(_) => {
                        syn::Error::new(span, "Unexpected token. Expected field.")
                    }
                    syntax::Error::ExpectedVerb(_) => syn::Error::new(
                        span,
                        "Expected a macro verb: `delete`, `prepend`, `replace`, or `append` here.",
                    ),
                    syntax::Error::ItemKeyword(_) => {
                        syn::Error::new(span, "Expected `schema` or `operation` keywords")
                    }
                };
                tokens.extend(syn_err.into_compile_error());
            }
            tokens.into()
        }
    }
}
