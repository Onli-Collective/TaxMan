#[doc(hidden)]
#[cfg(feature = "macros")]
pub mod __;

#[cfg(feature = "codegen")]
pub mod codegen;
#[cfg(feature = "codegen")]
pub mod config;
#[cfg(feature = "codegen")]
pub mod typegen;

#[cfg(feature = "macros")]
pub use taxman_macros::*;
