use std::ops::ControlFlow;

use proc_macro2::Span;
use syn::{Token, punctuated::Punctuated};

use crate::{
    fsyn::{self, PunctuatedExt, Spanned},
    ide::{self, DocumentableAs, DocumentableExt as _},
    syntax::{Error, ParseBuffer, ParseStream, kw},
};

/// Docs for context-dependent question mark usage.
mod question {
    pub const NAME: &[&str] = &["renaming", "question"];
    pub const TYPE: &[&str] = &["types", "question"];
}

/// A user-provided override (or `?`) for the name of a field or schema.
pub enum Name {
    Ident(syn::Ident),
    Question(Token![?]),
}

impl fsyn::Spanned for Name {
    fn span(&self) -> Span {
        match self {
            Name::Ident(ident) => ident.span(),
            Name::Question(question) => question.span(),
        }
    }
}

impl fsyn::Parse<Error> for Name {
    fn parse(input: ParseStream) -> Option<Self> {
        if input.peek(Token![?]) {
            let question: Token![?] = input.parse()?;
            return Some(Self::Question(question.document_as(input, question::NAME)));
        }

        if input.peek(syn::Ident) {
            return Some(Self::Ident(input.parse()?));
        }

        input.error(Error::ExpectedName(input.span()));

        None
    }
}

/// Syntax for overriding (or querying a name) `as ?` or as `as ident`.
pub struct Renaming {
    pub as_token: kw::As,
    pub name: Name,
}

impl fsyn::Parse<Error> for Renaming {
    fn parse(input: ParseStream) -> Option<Self> {
        let as_token = input.parse()?;

        Some(Self {
            as_token,
            name: input.parse()?,
        })
    }
}

/// Selection syntax.
///
/// Either:
/// - `"id_here"` for schema and operation ids.
/// - `at ...` for more advanced pattern searching.
pub enum Selection {
    Ident(syn::LitStr),
    At(kw::at, Pat),
}

impl Selection {
    const NAESPACE_PATH: &[&str] = &["selector"];
}

impl fsyn::Parse<Error> for Selection {
    fn parse(input: ParseStream) -> Option<Self> {
        if input.peek(syn::LitStr) {
            return Some(Self::Ident(input.parse()?));
        }

        if input.peek(kw::at) {
            let at = input.parse::<kw::at>()?.document(input);
            return Some(Self::At(at, input.parse()?));
        }

        // Handle Error.
        let span = ide::handle_error_with_autocomplete(input, Self::NAESPACE_PATH, input.span());
        input.error(syn::Error::new(
            span,
            "Expected either `at` keyword, or a schema id (string literal)",
        ));

        None
    }
}

/// Selection patterns which are used for more complex matching
/// of schemas/operations.
pub enum Pat {
    // Base patterns
    Id(PatId),
    Path(PatPath),

    // Compound patterns
    Member(PatMember),
    Method(PatMethod),
    Index(PatIndex),
}

impl fsyn::Spanned for Pat {
    fn span(&self) -> proc_macro2::Span {
        match self {
            Pat::Id(pat_id) => pat_id.span(),
            Pat::Path(pat_path) => pat_path.span(),
            Pat::Member(pat_member) => pat_member.span(),
            Pat::Method(pat_method) => pat_method.span(),
            Pat::Index(pat_index) => pat_index.span(),
        }
    }
}

/// Simple `"id"` syntax.
pub struct PatId {
    pub lit_str: syn::LitStr,
}

impl fsyn::Spanned for PatId {
    fn span(&self) -> proc_macro2::Span {
        self.lit_str.span()
    }
}

/// `["/path/etcs..."]` syntax to find a specific Path Item by its path.
pub struct PatPath {
    pub bracket_token: syn::token::Bracket,
    pub path: syn::LitStr,
}

impl fsyn::Spanned for PatPath {
    fn span(&self) -> proc_macro2::Span {
        self.bracket_token.span.span()
    }
}

/// Access a field on an object. Note this is *not* for properties...
pub struct PatMember {
    pub base: Box<Pat>,
    pub dot_token: Token![.],
    pub member: syn::Member,
}

impl fsyn::Spanned for PatMember {
    fn span(&self) -> proc_macro2::Span {
        self.base.span().join(self.member.span()).unwrap()
    }
}

/// Method `expr.call(...)` syntax to allow users to specify specific properties
/// (often not valid Rust identifiers.)
pub struct PatMethod {
    pub base: Box<Pat>,
    pub dot_token: Token![.],
    pub ident: syn::Ident,
    pub paren_token: syn::token::Paren,
    pub args: Punctuated<syn::Expr, Token![,]>,
}

impl fsyn::Spanned for PatMethod {
    fn span(&self) -> proc_macro2::Span {
        self.base.span().join(self.paren_token.span.span()).unwrap()
    }
}

/// Allows users to get properties from schemas to get nested schemas.
pub struct PatIndex {
    pub base: Box<Pat>,
    pub bracket_token: syn::token::Bracket,
    pub index: Box<syn::Expr>,
}

impl fsyn::Spanned for PatIndex {
    fn span(&self) -> proc_macro2::Span {
        self.base
            .span()
            .join(self.bracket_token.span.span())
            .unwrap()
    }
}

impl Pat {
    /// Parse only the valid base patterns.
    pub fn parse_base(input: &mut ParseBuffer) -> Option<Self> {
        if input.peek(syn::token::Bracket) {
            let (bracket_token, mut inner) = input.bracketed()?;

            return Some(Self::Path(PatPath {
                bracket_token,
                path: inner.parse()?,
            }));
        }

        if input.peek(syn::LitStr) {
            return Some(Self::Id(PatId {
                lit_str: input.parse()?,
            }));
        }

        input.error(Error::ExpectedPat(input.span()));

        None
    }
}

impl fsyn::Parse<Error> for Pat {
    fn parse(input: ParseStream) -> Option<Self> {
        let mut base = Self::parse_base(input)?;

        loop {
            if input.peek(syn::token::Bracket) {
                let (bracket_token, mut inner) = input.bracketed()?;
                base = Pat::Index(PatIndex {
                    base: Box::new(base),
                    bracket_token,
                    index: inner.parse()?,
                });

                continue;
            }

            if !input.peek(Token![.]) {
                break;
            }

            let dot_token: Token![.] = input.parse()?;

            if !input.peek(syn::Ident) {
                // Be slightly nicer to IDEs to allow for autocomplete for <pat>.|
                input.error(syn::Error::new(input.span(), "Expected identifier here"));
                break;
            }

            // Determine if `.call(..)` or just `.field` syntax.
            if input.peek2(syn::token::Paren) {
                let ident: syn::Ident = input.parse()?;
                let (paren_token, mut inner) = input.parenthesized()?;
                base = Self::Method(PatMethod {
                    base: Box::new(base),
                    dot_token,
                    ident,
                    paren_token,
                    args: Punctuated::fparse_terminated(&mut inner)?,
                });
            } else {
                let member: syn::Member = input.parse()?;

                base = Self::Member(PatMember {
                    base: Box::new(base),
                    dot_token,
                    member,
                })
            }
        }

        // Generate IDE autocomplete/hover stuff for the fields and type name.
        ide::pass::pat(input, ide::pass::pat::PatTarget::Schema, &base);

        Some(base)
    }
}

/// Valid kinds of schema representations.
pub enum Kind {
    Struct(KindStruct),
    Enum(KindEnum),
    Type(KindType),
}

impl Kind {
    const NAMESPACE_PATH: &[&str] = &["kind"];
}

impl fsyn::Parse<Error> for Kind {
    fn parse(input: ParseStream) -> Option<Self> {
        if input.peek(Token![struct]) {
            return Some(Self::Struct(input.parse()?));
        }

        if input.peek(Token![enum]) {
            return Some(Self::Enum(input.parse()?));
        }

        if input.peek(Token![type]) {
            return Some(Self::Type(input.parse()?));
        }

        let span = ide::handle_error_with_autocomplete(input, Self::NAMESPACE_PATH, input.span());
        input.error(Error::ExpectedKind(span));

        None
    }
}

/// Struct schemas. `schema ... ~ struct ...`
pub struct KindStruct {
    pub struct_token: Token![struct],
    pub fields: Fields,
    pub semi_token: Option<Token![;]>,
}

impl KindStruct {
    const PATH: &[&str] = &["kind", "struct"];
}

impl fsyn::Parse<Error> for KindStruct {
    fn parse(input: ParseStream) -> Option<Self> {
        let struct_token = input
            .parse::<Token![struct]>()?
            .document_as(input, Self::PATH);

        let fields: Fields = Fields::parse(input, FieldCtx::Struct)?;

        let semi_token = if let Fields::Unnamed(_) | Fields::Unit = &fields {
            let semi_token: Token![;] = input.parse()?;
            Some(semi_token)
        } else {
            None
        };

        Some(Self {
            struct_token,
            fields,
            semi_token,
        })
    }
}

/// Allegory of [syn::Fields]
pub enum Fields {
    Unnamed(FieldsUnnamed),
    Named(FieldsNamed),
    Unit,
}

enum FieldCtx {
    Struct,
    Enum,
}

impl Fields {
    fn parse(input: ParseStream, ctx: FieldCtx) -> Option<Self> {
        if input.peek(syn::token::Paren) {
            return Some(Self::Unnamed(input.parse()?));
        }

        if input.peek(syn::token::Brace) {
            return Some(Self::Named(input.parse()?));
        }

        match ctx {
            FieldCtx::Struct => {
                if input.peek(Token![;]) {
                    return Some(Self::Unit);
                }

                input.error(syn::Error::new(
                    input.span(),
                    "Expected either parentheses `()`, braces `{}`, or semicolon `;` here",
                ));
            }
            FieldCtx::Enum => {
                // For Unit Variants...
                if input.peek(syn::parse::End) || input.peek(Token![,]) {
                    return Some(Self::Unit);
                }

                input.error(syn::Error::new(
                    input.span(),
                    "Expected either parentheses `()`, braces `{}`, or comma `,` here",
                ));
            }
        }

        None
    }
}

/// Allegory of [syn::FieldsUnnamed]
pub struct FieldsUnnamed {
    pub paren_token: syn::token::Paren,
    pub fields: Punctuated<Field, Token![,]>,
}
impl fsyn::Parse<Error> for FieldsUnnamed {
    fn parse(input: ParseStream) -> Option<Self> {
        let (paren_token, mut inner) = input.parenthesized()?;

        Some(Self {
            paren_token,
            fields: {
                let res = Punctuated::fparse_terminated_with(&mut inner, Field::parse_unnamed)?;

                if !inner.is_empty() {
                    inner.error(Error::ExpectedField(inner.span()));
                }

                res
            },
        })
    }
}

/// Allegory of [syn::FieldsNamed]
pub struct FieldsNamed {
    pub brace_token: syn::token::Brace,
    pub fields: Punctuated<Field, Token![,]>,
}
impl fsyn::Parse<Error> for FieldsNamed {
    fn parse(input: ParseStream) -> Option<Self> {
        let (brace_token, mut inner) = input.braced()?;

        Some(Self {
            brace_token,
            fields: {
                let res = Punctuated::fparse_terminated_with(&mut inner, Field::parse_named)?;

                if !inner.is_empty() {
                    inner.error(Error::ExpectedField(inner.span()));
                }

                res
            },
        })
    }
}

/// Allegory of [syn::Field] that allows for
/// renaming and type querying.
pub struct Field {
    pub attrs: Vec<Attribute>,
    pub id: Option<syn::LitStr>,
    pub renaming: Option<Renaming>,
    pub colon_token: Option<Token![:]>,
    pub ty: Type,
}

impl Field {
    /// Parse this field as part of a set of unnamed fields [FieldsUnnamed].
    pub fn parse_unnamed(input: &mut ParseBuffer) -> Option<Self> {
        Some(Self {
            attrs: Attribute::parse_outer(input)?,
            id: None,
            renaming: None,
            colon_token: None,
            ty: input.parse()?,
        })
    }

    /// Parse this field as part of a set of unnamed fields [FieldsNamed].
    pub fn parse_named(input: &mut ParseBuffer) -> Option<Self> {
        Some(Self {
            attrs: Attribute::parse_outer(input)?,
            id: Some(input.parse()?),
            renaming: input.parse(),
            colon_token: input.parse()?,
            ty: input.parse()?,
        })
    }
}

/// A type, which can be queried by appending a `?`.
pub struct Type {
    pub ty: Box<syn::Type>,
    pub question: Option<Token![?]>,
}

impl fsyn::Parse<Error> for Type {
    fn parse(input: ParseStream) -> Option<Self> {
        Some(Self {
            ty: input.parse()?,
            question: {
                if input.peek(Token![?]) {
                    input
                        .parse()
                        .map(|a: Token![?]| a.document_as(input, question::TYPE))
                } else {
                    None
                }
            },
        })
    }
}

/// Enum schema.
pub struct KindEnum {
    pub enum_token: Token![enum],
    pub brace_token: syn::token::Brace,
    pub variants: Punctuated<Variant, Token![,]>,
}

impl KindEnum {
    const PATH: &[&str] = &["kind", "enum"];
}

impl fsyn::Parse<Error> for KindEnum {
    fn parse(input: ParseStream) -> Option<Self> {
        let enum_token = input
            .parse::<Token![enum]>()?
            .document_as(input, Self::PATH);

        let (brace_token, mut inner) = input.braced()?;
        Some(Self {
            enum_token,
            brace_token,
            variants: Punctuated::fparse_terminated(&mut inner)?,
        })
    }
}

/// Allegory of [syn::Variant] that allows for renaming and type querying.
pub struct Variant {
    pub attrs: Vec<Attribute>,
    pub id: syn::LitStr,
    pub renaming: Option<Renaming>,
    pub fields: Fields,
}

impl fsyn::Parse<Error> for Variant {
    fn parse(input: ParseStream) -> Option<Self> {
        Some(Self {
            attrs: Attribute::parse_outer(input)?,
            id: input.parse()?,
            renaming: input.parse(),
            fields: Fields::parse(input, FieldCtx::Enum)?,
        })
    }
}

/// Type overrides for a schema.
///
/// This just means "actually just deserialize/serialize this type in place of this.".
pub struct KindType {
    pub type_token: Token![type],
    pub ty: Type,
    pub semi_token: Token![;],
}

impl KindType {
    const PATH: &[&str] = &["kind", "type"];
}

impl fsyn::Parse<Error> for KindType {
    fn parse(input: &mut ParseBuffer) -> Option<Self> {
        let type_token = input
            .parse::<Token![type]>()?
            .document_as(input, Self::PATH);
        Some(Self {
            type_token,
            ty: input.parse()?,
            semi_token: input.parse()?,
        })
    }
}

/// Allegory of [syn::Attribute] which only accepts
/// [AttributeVerb]-based attributes.
pub struct Attribute {
    pub pound_token: Token![#],
    pub bracket_token: syn::token::Bracket,
    pub verb: AttributeVerb,
    pub paren_token: syn::token::Paren,
    pub groups: Punctuated<syn::Meta, Token![,]>,
}

impl Attribute {
    pub fn parse_outer(input: &mut ParseBuffer) -> Option<Vec<Self>> {
        input.parse_repeatedly_with(Self::parse_single)
    }

    fn parse_single(input: &mut ParseBuffer) -> ControlFlow<(), Option<Self>> {
        if !input.peek(Token![#]) {
            return ControlFlow::Break(());
        }

        ControlFlow::Continue((move || -> Option<_> {
            let pound_token = input.parse()?;

            let (bracket_token, mut outer) = input.bracketed()?;
            let verb = AttributeVerb::parse(&mut outer, bracket_token.span.span())?;

            let (paren_token, mut inner) = outer.parenthesized()?;

            Some(Self {
                pound_token,
                bracket_token,
                verb,
                paren_token,
                groups: Punctuated::fparse_terminated(&mut inner)?,
            })
        })())
    }
}

/// Verbs that dictate what should be done with the provided attribute (groups).
#[derive(Clone, Copy)]
pub enum AttributeVerb {
    /// Remove the provided groups.
    Delete(kw::delete),
    /// Prepend the provided groups before any auto-generated attributes.
    Prepend(kw::prepend),
    /// Replace any matching auto-generated groups with these attribute groups.
    Replace(kw::replace),
    /// Append the provided groups after any auto-generated attributes.
    Append(kw::append),
}

impl PartialOrd for AttributeVerb {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(Ord::cmp(self, other))
    }
}

impl PartialEq for AttributeVerb {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Delete(_), Self::Delete(_))
                | (Self::Prepend(_), Self::Prepend(_))
                | (Self::Replace(_), Self::Replace(_))
                | (Self::Append(_), Self::Append(_))
        )
    }
}

impl Eq for AttributeVerb {}

impl Ord for AttributeVerb {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use AttributeVerb::*;
        use std::cmp::Ordering::*;
        match (self, other) {
            (Delete(_), Delete(_))
            | (Prepend(_), Prepend(_))
            | (Replace(_), Replace(_))
            | (Append(_), Append(_)) => Equal,

            (Delete(_), Prepend(_)) => Less,
            (Delete(_), Replace(_)) => Less,
            (Delete(_), Append(_)) => Less,

            (Prepend(_), Delete(_)) => Greater,
            (Prepend(_), Replace(_)) => Less,
            (Prepend(_), Append(_)) => Less,

            (Replace(_), Delete(_)) => Greater,
            (Replace(_), Prepend(_)) => Greater,
            (Replace(_), Append(_)) => Less,

            (Append(_), Delete(_)) => Greater,
            (Append(_), Prepend(_)) => Greater,
            (Append(_), Replace(_)) => Greater,
        }
    }
}

impl AttributeVerb {
    /// This takes in a parent scope (the `[...]` itself) to allow for
    /// parsing errors to be neatly scoped within the `[]` instead
    /// of [Span::call_site], which is less helpful.
    fn parse(input: &mut ParseBuffer, parent: Span) -> Option<Self> {
        if input.peek(kw::delete) {
            return Some(Self::Delete(input.parse::<kw::delete>()?.document(input)));
        }
        if input.peek(kw::prepend) {
            return Some(Self::Prepend(input.parse::<kw::prepend>()?.document(input)));
        }
        if input.peek(kw::replace) {
            return Some(Self::Replace(input.parse::<kw::replace>()?.document(input)));
        }
        if input.peek(kw::append) {
            return Some(Self::Append(input.parse::<kw::append>()?.document(input)));
        }

        let span = ide::handle_error_with_autocomplete(input, kw::MACROS_MOD, parent);
        input.error(Error::ExpectedVerb(span));

        None
    }
}
