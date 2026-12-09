//! `fsyn` is a wrapper over [syn] which allows for parsers to emit errors without
//! completely failing (recoverable parsing), as well as emit tokens mid-way through parsing.
//!
//! - **Parsing** — Parsing in fsyn is built around [parser functions](Parse::parse) with the
//!   signature `fn(input: ParseStream)`.
//! - **Auxiliary Tokens** (`aux`) — These are tokens emitted regardless of any errors.
//!   they are present to enable additional features for IDEs, such as autocomplete,
//!   or documentation on hover. See [aux] for more details.
//!
//! Most methods on [syn::parse::ParseBuffer] are identical, with extension methods on
//! other syn types prefixed with `f` (example: [PunctuatedExt::fparse_terminated_with]).
//!

pub mod aux;
pub mod combinators;

pub use combinators::*;

use proc_macro2::{Span, TokenStream};

pub use aux::{Aux, WithAux};
use quote::ToTokens;

/// A result containing many errors, and any auxiliary tokens.
pub struct Result<T, E> {
    value: Option<T>,
    errors: Vec<E>,
    aux: Aux,
}

/// Wrapper over [syn::parse::ParseBuffer] to contain auxiliary tokens, and errors.
pub struct ParseBuffer<'aux, 'p, E> {
    input: syn::parse::ParseBuffer<'p>,
    aux: &'aux mut Aux,
    errors: &'aux mut Vec<E>,
}

/// Wrapper over [syn::parse::ParseStream] for [ParseBuffer].
pub type ParseStream<'r, 'aux, 'p, E> = &'r mut ParseBuffer<'aux, 'p, E>;

/// [syn::parse::ParseStream] wrapper methods
impl<'aux, 'p, E> ParseBuffer<'aux, 'p, E> {
    /// See [syn::parse::ParseBuffer::parse].
    pub fn parse<T>(&mut self) -> Option<T>
    where
        T: Parse<E>,
    {
        T::parse(self)
    }

    /// See [syn::parse::ParseBuffer::is_empty].
    pub fn is_empty(&self) -> bool {
        self.input.is_empty()
    }

    /// See [syn::parse::ParseBuffer::span].
    pub fn span(&self) -> Span {
        self.input.span()
    }

    /// See [syn::parse::ParseBuffer::cursor].
    pub fn cursor(&self) -> syn::buffer::Cursor<'_>
    where
        E: From<syn::Error>,
    {
        self.input.cursor()
    }

    /// See [syn::parse::ParseBuffer::peek].
    pub fn peek<T: syn::parse::Peek>(&self, token: T) -> bool {
        self.input.peek(token)
    }

    /// See [syn::parse::ParseBuffer::peek2].
    pub fn peek2<T: syn::parse::Peek>(&self, token: T) -> bool {
        self.input.peek2(token)
    }

    /// See [syn::parse::ParseBuffer::peek3].
    pub fn peek3<T: syn::parse::Peek>(&self, token: T) -> bool {
        self.input.peek3(token)
    }
}

/// Custom Methods
impl<'aux, 'p, E> ParseBuffer<'aux, 'p, E> {
    /// Add an error to the list of errors in [ParseBuffer].
    pub fn error(&mut self, error: impl Into<E>) {
        self.errors.push(error.into());
    }

    /// Add a syntax node to the auxiliary token stream.
    pub fn aux(&mut self, node: impl ToTokens) {
        aux::anon_const_shell(self.aux, node);
    }
}

/// Allegory of [syn::parse::Parse] allowing for auxiliary tokens and multiple errors.
pub trait Parse<E>: Sized {
    fn parse(input: ParseStream<E>) -> Option<Self>;
}

/// Any function pointer with the [Parse::parse] signature.
type ParserFn<E, T> = fn(ParseStream<E>) -> Option<T>;

/// Extension methods for [syn::punctuated::Punctuated] with our types.
pub trait PunctuatedExt<E, T, P>: Sized {
    /// See [syn::punctuated::Punctuated::parse_terminated_with].
    fn fparse_terminated_with(input: ParseStream<E>, parser: ParserFn<E, T>) -> Option<Self>
    where
        P: Parse<E>;

    /// See [syn::punctuated::Punctuated::parse_terminated].
    fn fparse_terminated(input: ParseStream<E>) -> Option<Self>
    where
        P: Parse<E>,
        T: Parse<E>,
    {
        Self::fparse_terminated_with(input, <T as Parse<E>>::parse)
    }
}

/// Allegory of [syn::parse::Parser] to work with custom errors and
/// pass auxiliary tokens.
pub trait Parser<E>: Sized {
    /// See [syn::parse::Parser::Output].
    type Output;
    /// See [syn::parse::Parser::parse2].
    fn parse2(self, tokens: TokenStream) -> Result<Self::Output, E>;
    /// See [syn::parse::Parser::parse].
    fn parse(self, tokens: proc_macro::TokenStream) -> Result<Self::Output, E> {
        self.parse2(tokens.into())
    }
}

/// Extension trait for [syn::spanned::Spanned] to use for our types.
pub trait Spanned {
    /// See [syn::spanned::Spanned::span].
    fn span(&self) -> Span;
}

/// See [fn@syn::parse].
pub fn parse<E, T>(tokens: proc_macro::TokenStream) -> Result<T, E>
where
    T: Parse<E>,
    E: From<syn::Error>,
{
    Parser::parse2(T::parse, tokens.into())
}

/// See [fn@syn::parse2].
pub fn parse2<E, T>(tokens: TokenStream) -> Result<T, E>
where
    T: Parse<E>,
    E: From<syn::Error>,
{
    Parser::parse2(T::parse, tokens)
}

impl<T, Err> Result<T, Err> {
    /// Similar to [Result::ok], but also return [Aux] tokens.
    pub fn ok(self) -> WithAux<Option<T>> {
        (self.value, self.aux)
    }

    /// Similar to [Result::err], but also return [Aux] tokens.
    pub fn err(self) -> WithAux<Vec<Err>> {
        (self.errors, self.aux)
    }

    /// Collapse this into an ordinary Rust [Result](std::result::Result) with [Aux] tokens
    /// passed in each branch.
    pub fn into_result(self) -> std::result::Result<WithAux<T>, WithAux<Vec<Err>>> {
        match self {
            Self {
                value: Some(value),
                errors,
                aux,
            } if errors.is_empty() => Ok((value, aux)),
            Self {
                value: Some(_),
                errors,
                aux,
            } => Err((errors, aux)),
            Self {
                value: None,
                errors,
                aux,
            } => Err((errors, aux)),
        }
    }

    /// Ignore the result itself, only get the [Aux] tokens.
    pub fn aux(self) -> Aux {
        self.aux
    }
}

impl<E, T, P> PunctuatedExt<E, T, P> for syn::punctuated::Punctuated<T, P> {
    fn fparse_terminated_with(input: ParseStream<E>, parser: ParserFn<E, T>) -> Option<Self>
    where
        P: Parse<E>,
    {
        let mut punctuated = syn::punctuated::Punctuated::new();

        loop {
            if input.is_empty() {
                break;
            }
            punctuated.push_value(parser(input)?);

            if input.is_empty() {
                break;
            }
            punctuated.push_punct(input.parse()?);
        }

        Some(punctuated)
    }
}

/// Extracts an [Err] from a [syn::Result] if exists, and passes into an error vec within [ParseBuffer].
fn wrap_syn_result<T, E>(errors: &mut Vec<E>, result: syn::Result<T>) -> Option<T>
where
    E: From<syn::Error>,
{
    match result {
        Ok(value) => Some(value),
        Err(err) => {
            errors.push(E::from(err));
            None
        }
    }
}

impl<E, T: syn::parse::Parse> Parse<E> for T
where
    E: From<syn::Error>,
{
    fn parse(input: ParseStream<E>) -> Option<Self> {
        wrap_syn_result(input.errors, syn::parse::Parse::parse(&input.input))
    }
}

impl<E, F, T> Parser<E> for F
where
    F: FnOnce(ParseStream<E>) -> Option<T>,
    E: From<syn::Error>,
{
    type Output = T;

    fn parse2(self, tokens: TokenStream) -> Result<Self::Output, E> {
        let mut aux = Aux::default();
        let mut errors: Vec<E> = Vec::new();

        let mut value = None;

        // This allows partial parsing as syn returns Err(_) if it notices that there are tokens left over.
        if let Err(err) = syn::parse::Parser::parse2(
            |input: syn::parse::ParseStream| {
                use syn::parse::discouraged::Speculative as _;

                let mut buffer = ParseBuffer {
                    input: input.fork(),
                    aux: &mut aux,
                    errors: &mut errors,
                };
                value = self(&mut buffer);
                input.advance_to(&buffer.input);
                if !errors.is_empty() || value.is_none() {
                    let _ = input.parse::<TokenStream>();
                }
                Ok(())
            },
            tokens,
        ) {
            errors.push(E::from(err));
        }

        Result { value, errors, aux }
    }
}

impl<'aux, 'p, E> ParseBuffer<'aux, 'p, E>
where
    E: From<syn::Error>,
{
    /// Parse braces `{}`, and return the inner [ParseBuffer] within them.
    pub fn braced<'l>(&'l mut self) -> Option<(syn::token::Brace, ParseBuffer<'l, 'p, E>)> {
        parse_delimited(self, syn::__private::parse_braces, |delim| {
            (delim.token, delim.content)
        })
    }

    /// Parse parentheses `()`, and return the inner [ParseBuffer] within them.
    pub fn parenthesized(&mut self) -> Option<(syn::token::Paren, ParseBuffer<'_, 'p, E>)> {
        parse_delimited(self, syn::__private::parse_parens, |delim| {
            (delim.token, delim.content)
        })
    }

    /// Parse brackets `[]`, and return the inner [ParseBuffer] within them.
    pub fn bracketed(&mut self) -> Option<(syn::token::Bracket, ParseBuffer<'_, 'p, E>)> {
        parse_delimited(self, syn::__private::parse_brackets, |delim| {
            (delim.token, delim.content)
        })
    }
}

/// Wrapper over the `syn::__private::parse_*` methods to convert the results/return values.
fn parse_delimited<'l, 'aux, 'b, 'p: 'b, T, U, E>(
    input: &'l mut ParseBuffer<'aux, 'p, E>,
    group_fn: fn(&syn::parse::ParseBuffer<'p>) -> syn::Result<T>,
    mapper: fn(T) -> (U, syn::parse::ParseBuffer<'p>),
) -> Option<(U, ParseBuffer<'l, 'p, E>)>
where
    E: From<syn::Error>,
{
    wrap_syn_result(input.errors, group_fn(&input.input))
        .map(mapper)
        .map(|(token, buffer)| {
            (
                token,
                ParseBuffer {
                    input: buffer,
                    aux: input.aux,
                    errors: input.errors,
                },
            )
        })
}

impl<S: syn::spanned::Spanned> Spanned for S {
    fn span(&self) -> Span {
        syn::spanned::Spanned::span(self)
    }
}
