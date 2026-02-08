//! # trait-morph
//!
//! A lightweight procedural macro to transform `async fn` in traits into `-> impl Future` with explicit bounds.
//!
//! This crate provides an attribute macro [`#[morph]`](macro@morph) that allows you to define async traits
//! where the returned futures are not boxed (as with `async-trait`), but instead use
//! `impl Future` (RPITIT - Return Position Impl Trait In Trait). Crucially, it lets you specify bounds like `Send`, `Sync`, or `'static`
//! that the returned future must satisfy.
//!
//! ## Why use `trait-morph`?
//!
//! - **Zero-Cost Abstractions**: No heap allocation (boxing) for futures unless explicitly desired.
//! - **Explicit Bounds**: Control whether your async traits are `Send` (for multi-threaded executors like Tokio) or not.
//! - **Drop-in Simplicity**: Annotate your trait with `#[morph]` and specify bounds if needed.
//! - **Desugaring**: It desugars `async fn foo() -> T` into `fn foo() -> impl Future<Output = T> + Bounds`.
//!
//! ## Usage
//!
//! Note: This crate leverages RPITIT, which requires Rust 1.75+.
//!
//! ### Basic Usage (Multi-threaded)
//!
//! To make a trait method return a `Send` future (required for `tokio::spawn` and other work-stealing executors):
//!
//! ```rust
//! use trait_morph::morph;
//!
//! #[morph(Send)]
//! pub trait AsyncService {
//!     async fn process(&self) -> String;
//! }
//!
//! struct MyService;
//!
//! impl AsyncService for MyService {
//!     async fn process(&self) -> String {
//!         "Done".into()
//!     }
//! }
//! ```
//!
//! ### Multiple Bounds
//!
//! You can enforce multiple bounds, such as `Send + Sync`:
//!
//! ```rust
//! # use trait_morph::morph;
//! #[morph(Send + Sync)]
//! trait Worker {
//!     async fn run(&self);
//! }
//! ```
//!
//! ### Single-threaded (No Bounds)
//!
//! If you are using a single-threaded runtime (like `tokio::task::LocalSet` or `glommio`) and
//! your futures are not `Send` (e.g. they hold `Rc`), you can omit the bounds.
//!
//! ```rust
//! # use trait_morph::morph;
//! #[morph]
//! trait LocalTask {
//!     async fn execute(&self);
//! }
//! ```
#![no_std]

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    ItemTrait, ReturnType, Token, TraitItem, TypeParamBound, parse::Parser, parse_macro_input,
    parse_quote, punctuated::Punctuated,
};

/// Transforms an `async fn` in a trait into a function returning `impl Future` with specified bounds.
///
/// This macro iterates over all methods in the trait. If a method is `async`, it:
/// 1. Removes the `async` keyword.
/// 2. Changes the return type implies `impl core::future::Future<Output = OriginalReturn> + Bounds`.
/// 3. Wraps any default body in an `async move` block.
///
/// # Arguments
///
/// The macro accepts a list of bounds separated by `+`. Common bounds include `Send`, `Sync`, and `'static`.
///
/// # Examples
///
/// ## Returning `Send` Futures
///
/// ```rust
/// use trait_morph::morph;
///
/// #[morph(Send)]
/// trait Database {
///     async fn query(&self, sql: &str) -> Option<u32>;
/// }
///
/// // Expands roughly to:
/// // trait Database {
/// //     fn query(&self, sql: &str) -> impl Future<Output = Option<u32>> + Send;
/// // }
/// ```
///
/// ## Returning `Send + Sync` Futures
///
/// ```rust
/// # use trait_morph::morph;
/// #[morph(Send + Sync)]
/// trait Compute {
///     async fn compute(&self) -> i32;
/// }
/// ```
///
/// ## Local Futures (No Bounds)
///
/// ```rust
/// # use trait_morph::morph;
/// #[morph]
/// trait LocalFn {
///     async fn render(&self);
/// }
/// ```
#[proc_macro_attribute]
pub fn morph(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut item_trait = parse_macro_input!(input as ItemTrait);
    let parser = Punctuated::<TypeParamBound, Token![+]>::parse_terminated;

    // Parse the arguments as a list of bounds (e.g., Send + Sync)
    let bounds = match parser.parse(args) {
        Ok(b) => b,
        Err(e) => return e.to_compile_error().into(),
    };

    // Transform async methods
    for item in &mut item_trait.items {
        if let TraitItem::Fn(method) = item {
            if method.sig.asyncness.is_some() {
                // Remove async keyword
                method.sig.asyncness = None;

                // Determine the original return type
                let ret_type = match &method.sig.output {
                    ReturnType::Default => quote!(()),
                    ReturnType::Type(_, ty) => quote!(#ty),
                };

                // Create the new return type: -> impl Future<Output = T> + Bounds
                // We need to carefully handle the bounds iteration
                let bounds_iter = bounds.iter();
                let new_output: ReturnType = parse_quote!(
                    -> impl ::core::future::Future<Output = #ret_type> + #(#bounds_iter)+*
                );
                method.sig.output = new_output;

                // Handle default implementations
                if let Some(block) = &mut method.default {
                    let new_block = quote!(
                        {
                            async move #block
                        }
                    );
                    *block = parse_quote!(#new_block);
                }
            }
        }
    }

    quote!(#item_trait).into()
}
