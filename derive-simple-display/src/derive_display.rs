use zotm::Zotm;
use quote::quote;

use format_parser::{Format, FormatPart};

#[inline]
pub fn derive_display(
    input: &syn::DeriveInput,
) -> proc_macro::TokenStream {

    match &input.data {

        syn::Data::Union(_) => {
            panic!("SimpleDisplay cannot apply to unions")
        }

        syn::Data::Enum(data) => {

            let (impl_gen, impl_ty_gen, impl_where_gen) = input.generics.split_for_impl();

            let mut branches = Vec::new();

            for variant in &data.variants {

                let variant_ident = &variant.ident;

                let variant_display = match Zotm::from_iter(
                    variant
                        .attrs
                        .iter()
                        .filter(|x| x.path().is_ident("display"))
                ) {
                    Zotm::One(x) => x,
                    Zotm::TooMany => panic!("#[display(...)] cannot be specified more than once on a variant"),
                    Zotm::Zero => panic!("#[display(...)] must be specified on each variant"),
                };

                let variant_display: syn::LitStr = variant_display
                    .parse_args()
                    .expect("#[display(...)] must have a string literal");

                let variant_format_lit = variant_display
                    .value();

                let variant_format: Format = variant_format_lit
                    .parse()
                    .unwrap();

                match &variant.fields {
                    syn::Fields::Unnamed(fields) => {

                        if variant_format.parts.iter().any(FormatPart::is_named) {
                            panic!("named format arguments are not allowed with a variant having unnamed arguments");
                        }

                        let positions = variant_format
                            .parts
                            .iter()
                            .filter(|x| x.is_positional())
                            .map(|x| match x {
                                FormatPart::Positional(n, _) => n,
                                _ => unreachable!(),
                            })
                            .collect::<std::collections::HashSet<_>>();

                        let rewritten_format: Format = variant_format
                            .parts
                            .iter()
                            .map(|x| match x {
                                FormatPart::Raw(x) => {
                                    FormatPart::Raw(x.clone())
                                }
                                FormatPart::Positional(n, s) => {
                                    FormatPart::Named(format!("value{n}"), s.clone())
                                }
                                FormatPart::Named{..} => unreachable!(),
                            })
                            .collect::<Vec<_>>()
                            .into();

                        let rewritten_format_lit = syn::LitStr::new(
                            rewritten_format.to_string().as_ref(),
                            variant_ident.span(),
                        );

                        let all_bind_names: Vec<_> = (0..fields.unnamed.len())
                            .map(|n| {
                                if positions.contains(&n) {
                                    format!("value{n}")
                                } else {
                                    format!("_value{n}")
                                }
                            })
                            .map(|x| syn::Ident::new(x.as_ref(), variant_ident.span()))
                            .collect();

                        let used_bind_names: Vec<_> = (0..fields.unnamed.len())
                            .filter(|x| positions.contains(x))
                            .map(|x| format!("value{x}"))
                            .map(|x| syn::Ident::new(x.as_ref(), variant_ident.span()))
                            .collect();

                        branches.push(quote! {
                            Self::#variant_ident (
                                #( ref #all_bind_names ),*
                            ) => {
                                write!(
                                    f,
                                    #rewritten_format_lit,
                                    #( #used_bind_names = #used_bind_names ),*
                                )
                            }
                        });
                    }

                    syn::Fields::Named(fields) => {

                        if variant_format.parts.iter().any(FormatPart::is_positional) {
                            panic!("positional format arguments are not allowed with a variant having named arguments");
                        }

                        let used_names = variant_format
                           .parts
                            .iter()
                            .filter(|x| x.is_named())
                            .map(|x| match x {
                                FormatPart::Named(n, _) => n,
                                _ => unreachable!(),
                            })
                            .map(|x| syn::Ident::new(x, variant_ident.span()))
                            .collect::<Vec<_>>();

                        let bind_names: Vec<_> = fields
                            .named
                            .iter()
                            .map(|x| x
                                .ident
                                .as_ref()
                                .expect("named field must have ident")
                            )
                            .collect();

                        branches.push(quote! {
                            Self::#variant_ident {
                                #( ref #bind_names , )*
                                ..
                            } => {
                                write!(
                                    f,
                                    #variant_format_lit,
                                    #( #used_names = #used_names ),*
                                )
                            }
                        });
                    }

                    syn::Fields::Unit => {
                        branches.push(quote! {
                            Self::#variant_ident => {
                                write!(f, #variant_format_lit)
                            }
                        });
                    }

                };

            }

            let enum_ident = &input.ident;

            quote! {
                impl #impl_gen ::core::fmt::Display
                    for #enum_ident #impl_ty_gen
                    #impl_where_gen
                {
                    fn fmt(
                        &self,
                        f: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        match *self {
                            #( #branches ),*
                        }
                    }
                }
            }.into()
        }

        syn::Data::Struct(data) => {

            let (impl_gen, impl_ty_gen, impl_where_gen) = input.generics.split_for_impl();

            let struct_display = match Zotm::from_iter(
                input
                    .attrs
                    .iter()
                    .filter(|x| x.path().is_ident("display"))
            ) {
                Zotm::One(x) => x,
                Zotm::TooMany => panic!("#[display(...)] cannot be specified more than once on this struct"),
                Zotm::Zero => panic!("#[display(...)] must be specified once on this struct"),
            };

            let struct_display: syn::LitStr = struct_display
                .parse_args()
                .expect("#[display(...)] must have a string literal");

            let struct_format_lit = struct_display
                .value();

            let struct_format: Format = struct_format_lit
                .parse()
                .unwrap();

            let struct_ident = &input.ident;

            match &data.fields {

                syn::Fields::Unnamed(fields) => {

                    if struct_format.parts.iter().any(FormatPart::is_named) {
                        panic!("named format arguments are not allowed with a struct having unnamed arguments");
                    }

                    let positions = struct_format
                        .parts
                        .iter()
                        .filter(|x| x.is_positional())
                        .map(|x| match x {
                            FormatPart::Positional(n, _) => n,
                            _ => unreachable!(),
                        })
                        .collect::<std::collections::HashSet<_>>();

                    let rewritten_format: Format = struct_format
                        .parts
                        .iter()
                        .map(|x| match x {
                            FormatPart::Raw(x) => {
                                FormatPart::Raw(x.clone())
                            }
                            FormatPart::Positional(n, s) => {
                                FormatPart::Named(format!("value{n}"), s.clone())
                            }
                            FormatPart::Named{..} => unreachable!(),
                        })
                        .collect::<Vec<_>>()
                        .into();

                    let rewritten_format_lit = syn::LitStr::new(
                        rewritten_format.to_string().as_ref(),
                        data.struct_token.span,
                    );

                    let used_bind_names: Vec<_> = (0..fields.unnamed.len())
                        .filter(|x| positions.contains(x))
                        .map(|x| format!("value{x}"))
                        .map(|x| syn::Ident::new(x.as_ref(), struct_ident.span()))
                        .collect();

                    quote! {
                        impl #impl_gen ::core::fmt::Display
                            for #struct_ident #impl_ty_gen
                            #impl_where_gen
                        {
                            fn fmt(
                                &self,
                                f: &mut ::core::fmt::Formatter<'_>,
                            ) -> ::core::fmt::Result {
                                write!(
                                    f,
                                    #rewritten_format_lit,
                                    #( #used_bind_names = self.#used_bind_names ),*
                                )
                            }
                        }
                    }.into()
                }

                syn::Fields::Named(_) => {

                    if struct_format.parts.iter().any(FormatPart::is_positional) {
                        panic!("positional format arguments are not allowed with a struct having named arguments");
                    }

                    let used_names = struct_format
                       .parts
                        .iter()
                        .filter(|x| x.is_named())
                        .map(|x| match x {
                            FormatPart::Named(n, _) => n,
                            _ => unreachable!(),
                        })
                        .map(|x| syn::Ident::new(x, struct_ident.span()))
                        .collect::<Vec<_>>();

                    quote! {
                        impl #impl_gen ::core::fmt::Display
                            for #struct_ident #impl_ty_gen
                            #impl_where_gen
                        {
                            fn fmt(
                                &self,
                                f: &mut ::core::fmt::Formatter<'_>,
                            ) -> ::core::fmt::Result {
                                write!(
                                    f,
                                    #struct_format_lit,
                                    #( #used_names = self.#used_names ),*
                                )
                            }
                        }
                    }.into()
                }

                syn::Fields::Unit => {
                    quote! {
                        impl #impl_gen ::core::fmt::Display
                            for #struct_ident #impl_ty_gen
                            #impl_where_gen
                        {
                            fn fmt(
                                &self,
                                f: &mut ::core::fmt::Formatter<'_>,
                            ) -> ::core::fmt::Result {
                                write!(f, #struct_format_lit)
                            }
                        }
                    }.into()
                }
            }

        }
    }
}
