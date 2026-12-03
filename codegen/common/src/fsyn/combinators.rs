//! Miscellaneous parsing methods that augment existing parsers.

use std::ops::ControlFlow;

use crate::fsyn::{Parse, ParseBuffer, ParseStream, Parser};

// TODO: Revisit this API.

impl<E> ParseBuffer<'_, '_, E> {
    /// Attempt to parse multiple times using a parsing function,
    /// until it returns [ControlFlow::Break] (for successful stop),
    /// or [ControlFlow::Continue]\([None]) for failure.
    pub fn parse_repeatedly_with<T>(
        &mut self,
        mut with: impl FnMut(ParseStream<E>) -> ControlFlow<(), Option<T>>,
    ) -> Option<Vec<T>> {
        let mut items: Vec<T> = Vec::new();

        loop {
            if self.is_empty() {
                break;
            }

            let flow = with(self);
            match flow {
                ControlFlow::Continue(Some(item)) => items.push(item),
                ControlFlow::Continue(None) => return None,
                ControlFlow::Break(()) => break,
            }
        }

        Some(items)
    }
}

pub fn repeatedly<E: From<syn::Error>, T: Parse<E>, F: FnMut(ParseStream<E>) -> Option<T>>(
    mut parser: F,
) -> impl Parser<E, Output = Vec<T>> {
    move |input: ParseStream<E>| {
        input.parse_repeatedly_with(|input| ControlFlow::Continue(parser(input)))
    }
}
