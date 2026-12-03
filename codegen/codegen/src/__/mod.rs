//! This module provides IDE autocomplete/documentation for [taxman_macros]
//! using a similar technique to
//! [`bon`](https://github.com/elastio/bon/blob/c6b012790f041663e4d6d0e5a8a1bc811b23dd08/bon-macros/src/util/ide.rs).
#![allow(unused, non_camel_case_types)]

/// Used for internal uses only...
#[doc(hidden)]
pub enum __ {}

#[doc(hidden)]
pub mod types {
    /// A question mark `?` can be used to reveal the automatically generated names and types
    /// for schemas.
    ///
    /// ## Example: Types
    /// You may also use `?` postfix after a type, or schema.
    /// In either case, the codegen will print out the full type.
    /// ```ignore
    /// // in example/lib.rs
    /// patches! {
    ///     schema "test-schema" {
    ///         // TIP: Use `_?` when you want to quickly get the type.
    ///         "original-field": _?, // [example/lib.rs:4:29] TYPE - FIELD "test-schema"."original-field": String
    ///         "field2": Arc<[_]>?, // [example/lib.rs:5:29] TYPE - FIELD "test-schema"."field2": Arc<[String]>
    ///     }
    /// }
    /// ```
    #[doc(hidden)]
    pub mod question {}
}

#[doc(hidden)]
pub mod renaming {
    // TODO: Docs!
    /// ***Optional***: `as` keyword
    pub fn r#as() -> ! {
        todo!()
    }

    /// A question mark `?` can be used to reveal the automatically generated names and types
    /// for schemas.
    ///
    /// ## Example: Renames
    /// You may use `?` as a replacement for renames, which makes the codegen
    /// print the name of the generated type or field name:
    /// ```ignore
    /// // in example/lib.rs
    /// patches! {
    ///     schema "test-schema" as ? { // [example/lib.rs:3:30] NAME - SCHEMA "test-schema" => TestSchema
    ///         "original-field" as ? : _,  // [example/lib.rs:4:30] NAME - FIELD "test-schema"."original-field" => original_field
    ///     }
    /// }
    /// ```
    #[doc(hidden)]
    pub mod question {}
}

#[doc(hidden)]
pub mod selector {
    /// ### `at` selector
    /// Lets you locate the [Schema](openapi::Schema) or [Operation](openapi::Operation) you wish to patch.
    ///
    /// ### Syntax
    /// `at <selector>` where `<selector>` is either:
    /// #### Path Item paths
    /// A [PathItem](openapi::PathItem) url (`["/order/{id}"]`) &mdash; refers to PathItem with the key of the provided path in [OpenAPI::paths](openapi::OpenApi::paths).
    /// #### Schema and Operation IDs
    /// - an ident (`ExampleId`) &mdash; refers to an id within the appropriate namespace, meaning:
    ///   - for [`schema`]: a valid key for schema within [Components::schemas](openapi::Components::schemas), i.e. `schema Example { ... }` refers to `components.schemas.Example` (JSON path).
    ///   - for [`operation`]: a matching [Operation::operation_id](openapi::Operation::operation_id) across all operations for this API, i.e. `operation Example` refers to the operation with `operation_id == "Example"`.
    /// #### Property, Key/Index accesses
    /// - *Property* access: use dot-syntax to get property of the correct type, i.e. `["/order/{id}"].get`, `Example.not`.
    /// - *Key/Index* accesses: use `(key)` syntax to get the value at that key or index, i.e. `["/order/{id}"].get.responses(200)`, `Example.anyOf(1)`.
    pub fn at() -> ! {
        todo!()
    }
}

#[doc(hidden)]
pub mod item {
    type __ = !;

    /// ### `schema` patches
    /// Modifies the type generation for a given schema.
    ///
    /// ### Examples
    /// ```ignore
    /// taxman::patches! {
    ///     schema at ["/order/{id}"].get.responses(200).content(JSON) as OrderOk {
    ///         "awkward-name" as order_id: _, // Rename this field.
    ///         "very-complex_name" as ?: _,   // Check what this field is auto-renamed as.
    ///         "another-field": String,       // Ascribe the type of a field.
    ///         "mystery_type": _?,            // Check what type is auto-ascribed for this field.
    ///     }
    /// }
    /// ```
    ///
    /// ### Signature
    /// ```ignore
    /// schema <selector> [as <renamedIdent>] { /* ... */ }
    /// ```
    ///
    /// #### Selectors
    /// You may either directly use:
    /// - an id by itself &mdash; `schema "Example"`.
    /// - [`at`] &mdash; `schema at "Example"`, `schema at ["/order/{id}"]`.
    ///
    /// #### Renaming the type
    /// You may change the generated Rust type name for this schema by appending `as NewName` to the end of the `schema` signature, i.e. `schema "bad-name" as NewName`.
    ///
    /// Alternatively, to see what this type is auto-renamed to, you may use `as ?`.
    ///
    /// ### Fields
    ///
    /// `<fieldName> [as <newName>] : <newType>`
    ///
    /// Including a field will override the type generator for that field and use your provided name, and/or ascribed type.
    ///
    /// Similarly to most idents, the field name can other be a Rust ident `ident`, or in quotes for non-Rust compliant names (`non-compliant-field`).
    ///
    /// #### Renaming a field
    ///
    /// Use the `as new_name` syntax. **NOTE**: this **MUST** be a valid Rust identifier (or `?`). It is recommended that you follow the
    /// [Rust API Naming Guidelines](https://rust-lang.github.io/api-guidelines/naming.html) (`snake_case` for fields).
    ///
    /// Example: `oldField as old_field`.
    ///
    /// You may use a [`?`](question) in place of an identifier to preview what the field will be auto-renamed to.
    ///
    /// #### Re-ascribing a type
    ///
    /// If you use `field: Type` syntax, the type for that field will be set to your provided type (`Type` in the example).
    ///
    /// You may use [`_`](OriginalType) as a placeholder for the original auto-ascribed type for a field, for example:
    /// - `field: _?` previews the type that is auto-ascribed.
    /// - `field: Option<_>` wraps the auto-ascribed type in an [Option].
    ///
    /// ### Macros
    ///
    /// You are not allowed to use any other attribute macros that are not listed below.
    ///
    /// You may use the [delete](macros::delete), [prepend](macros::prepend), [replace](macros::replace), [append](macros::append)
    /// helper macros on the schema type itself, or for a particular field.
    ///
    /// See [macros] for more information.
    ///
    pub fn schema(_: __) -> __ {
        unreachable!()
    }

    // TODO: Add docs.
    pub fn operation(_: __) -> __ {
        unreachable!()
    }
}

// TODO: Docs!
#[doc(hidden)]
pub mod kind {
    type __ = !;

    /// `struct` keyword
    pub fn r#struct(_: __) -> ! {
        todo!()
    }

    /// `enum` keyword
    pub fn r#enum(_: __) -> ! {
        todo!()
    }

    /// `type` keyword
    pub fn r#type(_: __) -> ! {
        todo!()
    }
}

/// Macro verbs allow you to modify the macros that are auto-generated for a particular type and its fields.
///
/// **TIPS** for documentation-writers:
/// - To add/replace rustdoc using the helper macros, use `doc = "My documentation!",`.
/// - In most cases when appending or prepending documentation, you will want to add
/// a blank `doc = "",` line at the start, or end respectively to split up the paragraphs.
///
///
/// ### Syntax
///
/// Use the verb as the path, with a parenthesized list
/// ```ignore
/// #[replace(
///     macro1(does stuff),
///     macro2 = "value",
///     // ...
/// )]
/// ```
/// With each item being the inside of a an attr macro, such as `#[macro1(does stuff)]` => `macro1(does stuff)`,
/// and same for `macro2` in the example.
///
/// This allows you to quickly add or replace multiple macros at once, with each macro being replaced/added in top-down order.
///
/// ### Macro Groups
/// Verbs work on the concept of macro "groups", which are simply all instances of a macro with the same path, for example:
///
/// ```ignore
/// #[doc = "One line of docs..."]
/// #[doc = ""]
/// #[doc = "And another!"]
/// ```
/// Acts as one macro group (`doc`), whereas
///
/// ```ignore
/// #[doc = "Number of apples in this fruit bowl."]
/// #[serde(default)]
/// #[serde(rename = "apples")]
/// ```
/// Is two macro groups (one `doc`, and the two `serde` macros).
///
/// This means that if you do:
/// ```ignore
/// #[replace(
///     doc = "Here's my summary line of my custom documentation.",
///     doc = "",
///     doc = "And here are the details: there aren't any!",
/// )]
/// schema Example {
///     /* ... */
/// }
/// ```
/// *All* `#[doc = ...]` macros are replaced with those three that are listed, in source code order.
///
#[doc(hidden)]
pub mod macros {
    type __ = !;

    /// Remove all instances of this group of attribute macros from the target.
    ///
    /// For [delete], you simply use the path itself, like so:
    /// ```ignore
    /// #[delete(doc)]       // Removes all generated `#[doc = ...]` attr macros from this type.
    /// schema Example {
    ///     #[delete(serde)] // Remove any #[serde(...)] attr macros on this field.
    ///     field,
    /// }
    /// ```
    pub fn delete(_: __) -> __ {
        unreachable!()
    }

    /// Prepend the following attribute macros for the target in source order before any auto-generated macros.
    ///
    /// Note that this macro appends *the **entire block as-is** in source order*.
    ///
    /// **TIP** for documentation-writers: In most cases when prepending documentation, you will want to add
    /// a blank `doc = "",` line at the end to split up the paragraphs.
    ///
    /// ### Example
    /// ```ignore
    /// #[prepend(
    ///     doc = "One, ",
    ///     doc = "Two, ",
    ///     doc = "Three.",
    ///     doc = "",
    /// )]
    /// schema Example {}
    /// ```
    ///
    /// Would add the line `One, Two, Three.` to the start of the documentation.
    pub fn prepend(_: __) -> __ {
        unreachable!()
    }

    /// Replace the existing attribute macro groups for the target with the ones listed.
    ///
    /// ### Example
    /// ```ignore
    /// schema Example {
    ///     #[replace(doc = "Now it's just me!")] // Replaces the entire documentation for this field.
    ///     field: u32,
    /// }
    /// ```
    pub fn replace(_: __) -> __ {
        unreachable!()
    }

    /// Append the following attribute macros for the target, after any auto-generated macros.
    ///
    /// **TIP** for documentation-writers: In most cases when appending documentation, you will want to add
    /// a blank `doc = "",` line at the start to split up the paragraphs.
    ///
    /// ### Example
    /// ```ignore
    /// #[append(
    ///     doc = "",
    ///     doc = "One, ",
    ///     doc = "Two, ",
    ///     doc = "Three.",
    /// )]
    /// schema Example {}
    /// ```
    ///
    /// Would add the line `One, Two, Three.` to the end of the documentation.
    pub fn append(_: __) -> __ {
        unreachable!()
    }
}

#[doc(hidden)]
#[allow(unused)]
pub mod pat {
    #[doc(hidden)]
    pub struct PathItem {
        /// A GET operation on this path.
        pub get: Operation,
        /// A PUT operation on this path.
        pub put: Operation,
        /// A POST operation on this path.
        pub post: Operation,
        /// A DELETE operation on this path.
        pub delete: Operation,
        /// A OPTIONS operation on this path.
        pub options: Operation,
        /// A HEAD operation on this path.
        pub head: Operation,
        /// A PATCH operation on this path.
        pub patch: Operation,
        /// A TRACE operation on this path.
        pub trace: Operation<!>,
    }

    pub enum Location {
        Query,
        Header,
        Path,
        Cookie,
    }

    pub use Location::*;

    impl PathItem {
        /// Parameters that are applicable for all the operations described under this path.
        pub fn parameter(&self, name: &'static str, location: Location) -> Parameter {
            unimplemented!()
        }
    }

    #[doc(hidden)]
    pub struct RequestBody {}

    pub type MediaType = Schema;

    impl RequestBody {
        /// The content of the request body. The key is a media type or media type range.
        ///
        /// **HINT**: You may use [`JSON`], [`XML`], and [`FORM`] as useful shorthand.
        pub fn content(&self, mime: &'static str) -> MediaType {
            unimplemented!()
        }
    }

    #[doc(hidden)]
    pub struct Operation<R = RequestBody> {
        /// The request body applicable for this operation.
        pub body: R,
    }

    impl Operation {
        /// Gets a parameter's schema by name and it's location.
        ///
        /// **TIP**: Locations are all in scope [value@Header] [Path] [Query] [Cookie].
        pub const fn parameter(&self, name: &'static str, location: Location) -> Parameter {
            unimplemented!()
        }

        /// Gets a particular response of this API operation.
        ///
        /// Valid values are:
        /// - HTTP response codes (e.g. 200, 404) as either ints or string literals.
        /// - HTTP response ranges ("2XX", "3XX", "4XX", "5XX") as string literals.
        /// - `default` as an ident.
        pub const fn response(&self, code: impl response::HttpStatus) -> Response {
            unimplemented!()
        }
    }

    #[doc(hidden)]
    pub struct Response {}

    impl Response {
        /// Gets the schema of a particular header.
        pub const fn header(&self, name: &str) -> Header {
            unimplemented!()
        }

        /// The content of the request body. The key is a media type or media type range.
        ///
        /// **HINT**: You may use [`JSON`](JSON), [`XML`](XML), and [`FORM`](FORM) as useful shorthand.
        pub const fn content(&self, mime: &str) -> MediaType {
            unimplemented!()
        }
    }

    #[doc(hidden)]
    pub type Header = Schema;
    #[doc(hidden)]
    pub type Parameter = Schema;

    #[doc(hidden)]
    pub struct Schema {}

    #[doc(hidden)]
    pub mod response {
        #[allow(non_camel_case_types)]
        pub struct default;

        #[doc(hidden)]
        pub trait HttpStatus {}

        impl HttpStatus for default {}
        impl HttpStatus for &'static str {}
        impl HttpStatus for u16 {}
    }
    /// ```
    /// # const VALUE: &str =
    /// "application/json"
    /// # ;
    /// ```
    pub const JSON: &str = "application/json";

    /// ```
    /// # const VALUE: &str =
    /// "application/xml"
    /// # ;
    /// ```
    pub const XML: &str = "application/xml";

    /// ```
    /// # const VALUE: &str =
    /// "application/x-www-form-urlencoded"
    /// # ;
    /// ```
    pub const FORM: &str = "application/x-www-form-urlencoded";
}

/// `_`: The auto-ascribed type for this field.
///
/// You may use `_` as a placeholder for when you wish to reuse the type inside a container, e.g. `Option<_>`, `Box<_>`.
#[doc(hidden)]
#[derive(
    Debug, Clone, Copy, serde::Serialize, serde::Deserialize, Hash, PartialEq, Eq, PartialOrd, Ord,
)]
pub enum OriginalType {}

impl Default for OriginalType {
    fn default() -> Self {
        unimplemented!()
    }
}

#[doc(hidden)]
pub mod reexports {
    pub use serde;
}
