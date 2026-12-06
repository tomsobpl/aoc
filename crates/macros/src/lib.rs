use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{ItemStruct, LitInt, parse_macro_input};

#[proc_macro_attribute]
pub fn solution(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut year: Option<u16> = None;
    let mut day: Option<u8> = None;

    // 1. Parse the arguments: year = u16, day = u8
    let arg_parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("year") {
            let lit: LitInt = meta.value()?.parse()?;
            year = Some(lit.base10_parse()?);
            Ok(())
        } else if meta.path.is_ident("day") {
            let lit: LitInt = meta.value()?.parse()?;
            day = Some(lit.base10_parse()?);
            Ok(())
        } else {
            Err(meta.error("unsupported argument, expected `year` or `day`"))
        }
    });
    parse_macro_input!(args with arg_parser);

    // 2. Parse the item the attribute sits on
    let item = parse_macro_input!(input as ItemStruct);
    let name = &item.ident;

    // 3. Validate
    let (Some(year), Some(day)) = (year, day) else {
        return syn::Error::new(Span::call_site(), "expected `year = ..., day = ...`")
            .to_compile_error()
            .into();
    };

    // 4. Generate: the original struct plus the registration
    quote! {
        #item

        impl ::aoc_core::SolutionMetaData for #name {
            fn year(&self) -> u16 { #year }
            fn day(&self) -> u8 { #day }
        }

        ::aoc_core::inventory::submit! {
            ::aoc_core::SolutionEntry {
                year: #year,
                day: #day,
                make: || ::std::boxed::Box::new(#name),
            }
        }
    }
    .into()
}
