//! Auxiliary tokens are tokens that are emitted during parsing,
//! regardless of the end outcome.
//!
//! This is especially useful for tricks that allow for IDE autocomplete/hover docs
//! which should always appear.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

/// Contains any auxiliary tokens obtained during parsing.
#[must_use = "Please emit the auxiliary tokens!"]
#[derive(Default)]
pub struct Aux(TokenStream);

/// An output with auxiliary tokens.
pub type WithAux<T> = (T, Aux);

impl ToTokens for Aux {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(self.0.clone());
    }

    fn to_token_stream(&self) -> TokenStream {
        self.0.clone()
    }

    fn into_token_stream(self) -> TokenStream
    where
        Self: Sized,
    {
        self.0
    }
}

/// Anonymous shell to isolate auxiliary items from outer scopes within the expanded code:
/// ```
/// #[allow(unused)]
/// #[doc(hidden)]
/// #[allow(unexpected_cfgs)]
/// const _: () = {
///     /* ... inner ... */
/// };
/// ```
pub fn anon_const_shell(stream: &mut Aux, inner: impl ToTokens) {
    stream.0.extend(quote! {
        #[allow(unused)]
        #[doc(hidden)]
        // #[cfg(rust_analyzer)]
        #[allow(unexpected_cfgs)]
        const _: () = { #inner };
    });
}
