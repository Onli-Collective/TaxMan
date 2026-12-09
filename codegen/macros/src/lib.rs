// TODO: Documentation...
#[proc_macro]
pub fn patch(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    common::patch(input)
}
