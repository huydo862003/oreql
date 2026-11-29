mod parse;

use proc_macro::TokenStream;
use quote::quote;

use parse::ConfigInput;

pub fn dialect_config_impl(input: TokenStream) -> TokenStream {
  let input = syn::parse_macro_input!(input as ConfigInput);

  let items = input.items.iter().map(|item| {
    let attrs = &item.attrs;
    let visibility = &item.visibility;
    let name = &item.name;
    let inner_type = &item.inner_type;

    if let Some(from_type) = &item.from_type {
      if let Some(derive_fn) = &item.derive_fn {
        let param_names: Vec<_> = derive_fn.params.iter().map(|param| &param.name).collect();
        let param_types: Vec<_> = derive_fn.params.iter().map(|param| &param.ty).collect();
        let default_args: Vec<_> = derive_fn
          .params
          .iter()
          .map(|param| &param.default_expr)
          .collect();
        let body = &derive_fn.body;
        let init_enum = quote::format_ident!("{}Init", name);

        quote! {
          #(#attrs)*
          #visibility struct #name<'a> {
            init: #init_enum<'a>,
            resolved: ::std::sync::OnceLock<#inner_type>,
          }

          enum #init_enum<'a> {
            Direct(#from_type),
            Derived(#(#param_types),*),
          }

          impl<'a> #name<'a> {
            /// Create from a user-facing config value (resolved lazily on first access)
            #[inline]
            #visibility const fn new(src: #from_type) -> Self {
              Self {
                init: #init_enum::Direct(src),
                resolved: ::std::sync::OnceLock::new(),
              }
            }

            /// Derive from dependent configs
            #[inline]
            #visibility const fn from(#(#param_names: #param_types),*) -> Self {
              Self {
                init: #init_enum::Derived(#(#param_names),*),
                resolved: ::std::sync::OnceLock::new(),
              }
            }
          }

          impl #name<'static> {
            /// Get the default config
            #[inline]
            #visibility fn default() -> &'static Self {
              static VALUE: ::std::sync::LazyLock<#name<'static>> =
                ::std::sync::LazyLock::new(|| #name::from(#(#default_args),*));
              &VALUE
            }
          }

          impl<'a> ::core::ops::Deref for #name<'a> {
            type Target = #inner_type;

            #[inline]
            fn deref(&self) -> &Self::Target {
              self.resolved.get_or_init(|| {
                let src = match self.init {
                  #init_enum::Direct(src) => src,
                  #init_enum::Derived(#(#param_names),*) => #body,
                };
                <#inner_type as ::core::convert::From<#from_type>>::from(src)
              })
            }
          }
        }
      } else {
        let default_expression = item.default_expression.as_ref().unwrap();
        quote! {
          #(#attrs)*
          #visibility struct #name {
            src: #from_type,
            resolved: ::std::sync::OnceLock<#inner_type>,
          }

          impl #name {
            /// Create from a user-facing config value (resolved lazily on first access)
            #[inline]
            #visibility const fn new(src: #from_type) -> Self {
              Self {
                src,
                resolved: ::std::sync::OnceLock::new(),
              }
            }

            /// Get the default config
            #[inline]
            #visibility fn default() -> &'static Self {
              static VALUE: #name = #name::new(#default_expression);
              &VALUE
            }
          }

          impl ::core::ops::Deref for #name {
            type Target = #inner_type;

            #[inline]
            fn deref(&self) -> &Self::Target {
              self.resolved.get_or_init(|| {
                <#inner_type as ::core::convert::From<#from_type>>::from(self.src)
              })
            }
          }
        }
      }
    } else if let Some(derive_fn) = &item.derive_fn {
      let param_names: Vec<_> = derive_fn.params.iter().map(|param| &param.name).collect();
      let param_types: Vec<_> = derive_fn.params.iter().map(|param| &param.ty).collect();
      let default_args: Vec<_> = derive_fn
        .params
        .iter()
        .map(|param| &param.default_expr)
        .collect();
      let body = &derive_fn.body;
      let init_enum = quote::format_ident!("{}Init", name);
      let has_lifetime_a = param_types
        .iter()
        .any(|ty| quote!(#ty).to_string().contains("'a"));
      let struct_generics = if has_lifetime_a {
        quote!(<'a>)
      } else {
        quote!()
      };
      let impl_generics = if has_lifetime_a {
        quote!(<'a>)
      } else {
        quote!()
      };
      let static_generics = if has_lifetime_a {
        quote!(<'static>)
      } else {
        quote!()
      };

      quote! {
        #(#attrs)*
        #visibility struct #name #struct_generics {
          init: #init_enum #struct_generics,
          resolved: ::std::sync::OnceLock<#inner_type>,
        }

        enum #init_enum #struct_generics {
          Direct(#inner_type),
          Derived(#(#param_types),*),
        }

        impl #impl_generics #name #struct_generics {
          /// Create from an inner value
          #[inline]
          #visibility const fn new(inner: #inner_type) -> Self {
            Self {
              init: #init_enum::Direct(inner),
              resolved: ::std::sync::OnceLock::new(),
            }
          }

          /// Derive from dependent configs
          #[inline]
          #visibility const fn from(#(#param_names: #param_types),*) -> Self {
            Self {
              init: #init_enum::Derived(#(#param_names),*),
              resolved: ::std::sync::OnceLock::new(),
            }
          }
        }

        impl #name #static_generics {
          /// Get the default config
          #[inline]
          #visibility fn default() -> &'static Self {
            static VALUE: ::std::sync::LazyLock<#name #static_generics> =
              ::std::sync::LazyLock::new(|| #name::from(#(#default_args),*));
            &VALUE
          }
        }

        impl #impl_generics ::core::ops::Deref for #name #struct_generics {
          type Target = #inner_type;

          #[inline]
          fn deref(&self) -> &Self::Target {
            match &self.init {
              #init_enum::Direct(inner) => inner,
              #init_enum::Derived(#(#param_names),*) => {
                self.resolved.get_or_init(|| {
                  let (#(#param_names,)*) = (#(*#param_names,)*);
                  #body
                })
              }
            }
          }
        }
      }
    } else {
      let default_expression = item.default_expression.as_ref().unwrap();
      quote! {
        #(#attrs)*
        #[repr(transparent)]
        #visibility struct #name(#inner_type);

        impl #name {
          /// Create from an inner value
          #[inline]
          #visibility const fn new(inner: #inner_type) -> Self {
            Self(inner)
          }

          /// Get the default config
          #[inline]
          #visibility fn default() -> &'static Self {
            use ::std::sync::LazyLock;
            static VALUE: LazyLock<#name> = LazyLock::new(|| #name(#default_expression));
            &VALUE
          }
        }

        impl ::core::ops::Deref for #name {
          type Target = #inner_type;

          #[inline]
          fn deref(&self) -> &Self::Target {
            &self.0
          }
        }
      }
    }
  });

  quote! { #(#items)* }.into()
}
