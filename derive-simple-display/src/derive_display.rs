use syn::spanned::Spanned;
use zotm::Zotm;
use quote::quote;

use format_parser::{Format, FormatPart};

enum DisplayAttrArgs {
    /// Usage like: #[display("...")]
    Format(Format),
    /// Usage like: #[display(todo)]
    Todo,
}

impl syn::parse::Parse for DisplayAttrArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {

        let span = input.span();

        if input.peek(syn::LitStr) {

            let value: syn::LitStr = input.parse()?;

            let format: Format = value.value()
                .parse()
                .map_err(|e| syn::Error::new_spanned(
                    value,
                    format!("failed to parse format string: {}", e),
                ))?;

            return Ok(DisplayAttrArgs::Format(format));

        } else if input.peek(syn::Ident) {

            let ident: syn::Ident = input.parse()?;

            if ident == "todo" {
                return Ok(DisplayAttrArgs::Todo);
            }
        }

        Err(syn::Error::new(
            span,
            "invalid usage of #[display(...)], use a format string or `todo`"
        ))
    }
}

struct DisplayAttr {
    pub args: DisplayAttrArgs,
}

impl DisplayAttr {

    pub fn from_attrs<'a, T>(
        span: proc_macro2::Span,
        attrs: T
    ) -> syn::Result<Self>
    where
        T: IntoIterator<Item=&'a syn::Attribute>,
    {

        let attrs = attrs
            .into_iter()
            .filter(|x| x.path().is_ident("display"));

        let attr = match Zotm::from_iter(attrs) {
            Zotm::One(x) => x,
            Zotm::TooMany => {
                return Err(syn::Error::new(
                    span,
                    "#[display(...)] cannot be specified more than once"
                ));
            }
            Zotm::Zero => {
                return Err(syn::Error::new(
                    span,
                    "#[display(...)] must be specified once"
                ));
            }
        };

        let args = attr.parse_args()?;

        Ok(Self {
            args,
        })
    }

    pub fn from_variant(variant: &syn::Variant) -> syn::Result<Self> {
        Self::from_attrs(
            variant.span(),
            &variant.attrs,
        )
    }

    pub fn from_struct(struct_: &syn::DeriveInput) -> syn::Result<Self> {
        Self::from_attrs(
            struct_.span(),
            &struct_.attrs,
        )
    }

}

#[inline]
pub fn derive_display(
    input: &syn::DeriveInput,
) -> syn::Result<proc_macro::TokenStream> {

    match &input.data {

        syn::Data::Union(_) => {
            panic!("SimpleDisplay cannot apply to unions")
        }

        syn::Data::Enum(data) => {

            let (impl_gen, impl_ty_gen, impl_where_gen) = input.generics.split_for_impl();

            let mut branches = Vec::new();

            for variant in &data.variants {

                let variant_ident = &variant.ident;

                let variant_attr = DisplayAttr::from_variant(variant)?;

                let variant_format = match variant_attr.args {
                    DisplayAttrArgs::Format(x) => x,
                    DisplayAttrArgs::Todo => {
                        branches.push(quote! {
                            Self::#variant_ident {..} => {
                                todo!()
                            }
                        });
                        continue;
                    }
                };

                let variant_format_lit = variant_format.to_string();

                match &variant.fields {
                    syn::Fields::Unnamed(fields) => {

                        if variant_format.parts.iter().any(FormatPart::is_named) {
                            panic!("named format arguments are not allowed with a variant having unnamed arguments");
                        }

                        let used_positions = variant_format
                            .used_positions()
                            .into_iter()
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
                                if used_positions.contains(&n) {
                                    format!("value{n}")
                                } else {
                                    format!("_value{n}")
                                }
                            })
                            .map(|x| syn::Ident::new(x.as_ref(), variant_ident.span()))
                            .collect();

                        let used_bind_names: Vec<_> = (0..fields.unnamed.len())
                            .filter(|x| used_positions.contains(x))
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
                            .used_names()
                            .into_iter()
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

            Ok(quote! {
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
            }.into())
        }

        syn::Data::Struct(data) => {

            let (impl_gen, impl_ty_gen, impl_where_gen) = input.generics.split_for_impl();

            let struct_ident = &input.ident;

            let struct_display = DisplayAttr::from_struct(input)?;

            let struct_format = match struct_display.args {
                DisplayAttrArgs::Format(x) => x,
                DisplayAttrArgs::Todo => {
                    return Ok(quote! {
                        impl #impl_gen ::core::fmt::Display
                            for #struct_ident #impl_ty_gen
                            #impl_where_gen
                        {
                            fn fmt(
                                &self,
                                f: &mut ::core::fmt::Formatter<'_>,
                            ) -> ::core::fmt::Result {
                                todo!()
                            }
                        }
                    }.into());
                }
            };

            let struct_format_lit = struct_format.to_string();

            match &data.fields {

                syn::Fields::Unnamed(fields) => {

                    if struct_format.parts.iter().any(FormatPart::is_named) {
                        panic!("named format arguments are not allowed with a struct having unnamed arguments");
                    }

                    let used_positions = struct_format
                        .used_positions()
                        .into_iter()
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
                        .filter(|x| used_positions.contains(x))
                        .map(|x| format!("value{x}"))
                        .map(|x| syn::Ident::new(x.as_ref(), struct_ident.span()))
                        .collect();

                    Ok(quote! {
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
                    }.into())
                }

                syn::Fields::Named(_) => {

                    if struct_format.parts.iter().any(FormatPart::is_positional) {
                        panic!("positional format arguments are not allowed with a struct having named arguments");
                    }

                    let used_names = struct_format
                        .used_names()
                        .into_iter()
                        .map(|x| syn::Ident::new(x, struct_ident.span()))
                        .collect::<Vec<_>>();

                    Ok(quote! {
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
                    }.into())
                }

                syn::Fields::Unit => {
                    Ok(quote! {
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
                    }.into())
                }
            }

        }
    }
}
