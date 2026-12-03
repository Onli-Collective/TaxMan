use proc_macro2::Span;
use quote::quote;

use crate::{
    fsyn::{ParseStream, Spanned},
    ide::DocPath,
    syntax::schema,
};

/// Base pattern for pattern syntax.
pub enum PatTarget {
    /// The user specified a schema id (`"id"` syntax) as the base of the pattern.
    Schema,
    /// The user specified a path item (`["/example/{id}"]`) as the base of the pattern.
    PathItem,
}

impl PatTarget {
    /// Ident for function parameter.
    pub fn ident(&self, span: Span) -> syn::Ident {
        syn::Ident::new(
            {
                match self {
                    PatTarget::Schema => "s",
                    PatTarget::PathItem => "p",
                }
            },
            span,
        )
    }

    /// Converts the appropriate ident into [syn::Expr].
    pub fn expr(&self, span: Span) -> syn::Expr {
        syn::Expr::Path(syn::ExprPath {
            attrs: Vec::new(),
            qself: None,
            path: self.ident(span).into(),
        })
    }

    /// Links to the associated type in the doc module to allow
    /// autocomplete for patterns.
    pub fn ty(&self) -> syn::Path {
        match self {
            PatTarget::Schema => DocPath(&["pat", "Schema"]),
            PatTarget::PathItem => DocPath(&["pat", "PathItem"]),
        }
        .to_path()
    }

    /// [syn::FnArg] (parameter) for this base pattern.
    pub fn arg(&self, span: Span) -> syn::FnArg {
        let ty = self.ty();
        syn::FnArg::Typed(syn::PatType {
            attrs: Vec::new(),
            pat: Box::new(syn::Pat::Ident(syn::PatIdent {
                attrs: Vec::new(),
                by_ref: None,
                mutability: None,
                ident: self.ident(span),
                subpat: None,
            })),
            colon_token: Default::default(),
            ty: Box::new(syn::Type::Path(syn::TypePath {
                attrs: Default::default(),
                qself: Default::default(),
                path: ty,
            })),
        })
    }
}

/// Convert a pattern into a Rust expression.
///
/// This allows us to emit this expression as an auxiliary token
/// to help the user write a pattern.
fn to_expr(pat: &schema::Pat) -> (syn::Expr, PatTarget, Span) {
    match pat {
        schema::Pat::Id(schema::PatId { lit_str }) => {
            let ctx = PatTarget::Schema;
            (ctx.expr(lit_str.span()), ctx, lit_str.span())
        }
        schema::Pat::Path(schema::PatPath { bracket_token, .. }) => {
            let ctx = PatTarget::PathItem;
            (
                ctx.expr(bracket_token.span.span()),
                ctx,
                bracket_token.span.span(),
            )
        }
        schema::Pat::Member(schema::PatMember {
            base,
            dot_token,
            member,
        }) => {
            let (base, ctx, span) = to_expr(base);
            (
                syn::Expr::Field(syn::ExprField {
                    attrs: Vec::new(),
                    base: Box::new(base),
                    dot_token: *dot_token,
                    member: member.clone(),
                }),
                ctx,
                span,
            )
        }
        schema::Pat::Method(schema::PatMethod {
            base,
            dot_token,
            ident,
            paren_token,
            args,
        }) => {
            let (base, ctx, span) = to_expr(base);
            (
                syn::Expr::MethodCall(syn::ExprMethodCall {
                    attrs: Vec::new(),
                    receiver: Box::new(base),
                    dot_token: *dot_token,
                    method: ident.clone(),
                    turbofish: None,
                    paren_token: *paren_token,
                    args: args.clone(),
                }),
                ctx,
                span,
            )
        }
        schema::Pat::Index(schema::PatIndex {
            base,
            bracket_token,
            index,
        }) => {
            let (base, ctx, span) = to_expr(base);
            (
                syn::Expr::Index(syn::ExprIndex {
                    attrs: Vec::new(),
                    expr: Box::new(base),
                    bracket_token: *bracket_token,
                    index: index.clone(),
                }),
                ctx,
                span,
            )
        }
    }
}

/// Generate a helper scope that will use type-checking to guide the user into
/// making a credible pattern.
pub fn pat<E>(input: ParseStream<E>, target: PatTarget, pat: &schema::Pat) {
    let (expr, ctx, span) = to_expr(pat);

    let path = DocPath(&["pat"]).to_path();
    let arg = ctx.arg(span);
    let target_ty = target.ty();

    input.aux(quote! {
        fn __(#arg) {
            // Bring all the appropriate things into scope from the pattern prelude.
            use #path::*;

            // Target the correct helper type for this context.
            // This allows rust-analyzer to help tell the user that
            // what they've put doesn't match.
            let _: #target_ty = #expr;
        }
    });
}
