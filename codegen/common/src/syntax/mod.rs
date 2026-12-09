use proc_macro2::Span;
use syn::Token;

use crate::{
    fsyn,
    ide::{self, DocumentableExt as _},
};

pub mod kw;
pub mod schema;

pub type ParseBuffer<'aux, 'p> = fsyn::ParseBuffer<'aux, 'p, Error>;
pub type ParseStream<'r, 'aux, 'p> = &'r mut ParseBuffer<'aux, 'p>;

/// Error type used for diagnostics.
#[derive(Debug)]
pub enum Error {
    Syn(syn::Error),

    // "Expected either identifier here or question `?`",
    ExpectedName(Span),

    // Expected either a schema id (string literal), or a path `[\"/path/here/{id}\"]`
    ExpectedPat(Span),

    // Expected `struct`, `enum`, or `type` keyword
    ExpectedKind(Span),

    // Unexpected token. Expected field.
    ExpectedField(Span),

    // "Expected a macro verb: `delete`, `prepend`, `replace`, or `append` here."
    ExpectedVerb(Span),

    // Expected `schema` or `operation` keywords
    ItemKeyword(Span),
}

impl fsyn::Spanned for Error {
    fn span(&self) -> Span {
        match self {
            Error::Syn(error) => error.span(),
            Error::ExpectedName(span) => *span,
            Error::ExpectedPat(span) => *span,
            Error::ExpectedKind(span) => *span,
            Error::ExpectedField(span) => *span,
            Error::ExpectedVerb(span) => *span,
            Error::ItemKeyword(span) => *span,
        }
    }
}

impl From<syn::Error> for Error {
    fn from(value: syn::Error) -> Self {
        Self::Syn(value)
    }
}

/// Top-most syntax nodes that let users patch either schemas or operations.
pub enum Item {
    Schema(Box<ItemSchema>),
    Operation(ItemOperation),
}

impl Item {
    const NAMESPACE_PATH: &[&str] = &["item"];
}

impl fsyn::Parse<Error> for Item {
    fn parse(input: ParseStream) -> Option<Self> {
        let attrs = schema::Attribute::parse_outer(input)?;

        if input.peek(kw::schema) {
            return ItemSchema::parse(attrs, input)
                .map(Box::new)
                .map(Self::Schema);
        }

        if input.peek(kw::operation) {
            return ItemOperation::parse(attrs, input).map(Self::Operation);
        }

        let span = ide::handle_error_with_autocomplete(input, Self::NAMESPACE_PATH, input.span());

        input.error(Error::ItemKeyword(span));

        None
    }
}

/// See `taxman::__::item::schema` docs for more info.
pub struct ItemSchema {
    pub attrs: Vec<schema::Attribute>,
    pub schema_token: kw::schema,
    pub selection: schema::Selection,
    pub renaming: Option<schema::Renaming>,
    pub tilde_token: Token![~],
    pub patch: schema::Kind,
}

impl ItemSchema {
    /// Attempt to parse this schema item using existing attributes.
    ///
    /// This two-stage parsing is to allow for IDE autocomplete after attribute macros...
    pub fn parse(attrs: Vec<schema::Attribute>, input: ParseStream) -> Option<Self> {
        let schema = Self {
            attrs,
            schema_token: input.parse::<kw::schema>()?.document(input),
            selection: input.parse()?,
            renaming: input.parse(),
            tilde_token: input.parse()?,
            patch: input.parse()?,
        };

        ide::pass::schema(input, &schema);
        Some(schema)
    }
}

/// See `taxman::__::item::operation` docs for more info.
pub struct ItemOperation {
    pub attrs: Vec<schema::Attribute>,
    pub operation_token: kw::operation,
}

impl ItemOperation {
    /// Attempt to parse this operation item using existing attributes.
    ///
    /// This two-stage parsing is to allow for IDE autocomplete after attribute macros...
    pub fn parse(attrs: Vec<schema::Attribute>, input: ParseStream) -> Option<Self> {
        Some(Self {
            attrs,
            operation_token: input.parse::<kw::operation>()?.document(input),
        })
    }
}
