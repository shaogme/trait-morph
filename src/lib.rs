#![no_std]
use proc_macro::TokenStream;
use quote::quote;
use syn::{
    ItemTrait, ReturnType, Token, TraitItem, TypeParamBound, parse::Parser, parse_macro_input,
    parse_quote, punctuated::Punctuated,
};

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
