//! Custom keywords for our syntax.

use syn::Token;

use crate::{
    fsyn,
    ide::{self, Documentable, DocumentableExt},
    syntax::{Error, ParseBuffer},
};

syn::custom_keyword!(schema);
syn::custom_keyword!(operation);
syn::custom_keyword!(at);

syn::custom_keyword!(delete);
syn::custom_keyword!(prepend);
syn::custom_keyword!(replace);
syn::custom_keyword!(append);

impl Documentable for schema {
    const PATH: &[&str] = &["item", "schema"];
}

impl Documentable for operation {
    const PATH: &[&str] = &["item", "operation"];
}

impl Documentable for at {
    const PATH: &[&str] = &["selector", "at"];
}

pub const MACROS_MOD: &[&str] = &["macros"];

impl Documentable for delete {
    const PATH: &[&str] = &["macros", "delete"];
}
impl Documentable for prepend {
    const PATH: &[&str] = &["macros", "prepend"];
}
impl Documentable for replace {
    const PATH: &[&str] = &["macros", "replace"];
}
impl Documentable for append {
    const PATH: &[&str] = &["macros", "append"];
}

pub struct As(Token![as]);

impl As {
    const NAMESPACE_PATH: &[&str] = &["renaming"];
}

impl DocumentableExt for As {
    fn document<E>(self, input: fsyn::ParseStream<E>) -> Self {
        input.aux(ide::DocPath(&["renaming", "as"]).to_use(self.0.span));
        self
    }
}

impl fsyn::Parse<Error> for As {
    fn parse(input: &mut ParseBuffer) -> Option<Self> {
        if input.peek(Token![as]) {
            let as_token: Token![as] = input.parse()?;
            ide::map_to_keyword(input, as_token.span);
            return Some(Self(as_token).document(input));
        }

        let _ = ide::handle_error_with_autocomplete(input, Self::NAMESPACE_PATH, input.span());

        None
    }
}
