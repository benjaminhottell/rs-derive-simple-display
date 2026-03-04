//! Provides the [`SimpleDisplay`] macro.

mod derive_display;

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
struct ReadmeDoctests;

#[doc = include_str!("../../README.md")]
#[cfg(doctest)]
struct RootReadmeDoctests;

#[proc_macro_derive(SimpleDisplay, attributes(display))]
pub fn derive_display(
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {

    let input = syn::parse_macro_input!(input as syn::DeriveInput);

    crate::derive_display::derive_display(&input)
}
