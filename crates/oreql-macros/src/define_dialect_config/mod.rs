mod parse;

use std::collections::{HashMap, VecDeque};

use proc_macro::TokenStream;
use quote::{format_ident, quote};

use parse::{ConfigStruct, FieldDefault};

use crate::define_dialect_config::parse::ConfigField;

/// Generate a dialect config struct with `Default`, `Clone`, and a `<Name>Builder` whose `build()` recomputes `fn(dependencies...)` fields from any overridden dependencies
pub fn define_dialect_config_impl(input: TokenStream) -> TokenStream {
  let config = syn::parse_macro_input!(input as ConfigStruct);
  let attrs = &config.attrs;
  let vis = &config.visibility;
  let name = &config.name;
  let generics = &config.generics;
  let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
  let builder_name = format_ident!("__{}Builder", name);

  let type_params: Vec<_> = generics.type_params().map(|param| &param.ident).collect();
  let has_generics = !type_params.is_empty();
  let marker_field = has_generics.then(|| {
    quote! {
      _marker: ::core::marker::PhantomData<fn() -> (#(#type_params,)*)>,
    }
  });
  let marker_init = has_generics.then(|| {
    quote! {
      _marker: ::core::marker::PhantomData,
    }
  });

  /* Config struct fields */

  let struct_fields = config.fields.iter().map(|field| {
    let field_attributes = &field.attrs;
    let field_visibility = &field.visibility;
    let field_name = &field.name;
    let field_type = &field.ty;
    /* Code generation */

    quote! {
      #(#field_attributes)*
      #field_visibility #field_name: #field_type,
    }
  });

  /* Builder struct fields and setters */

  let builder_fields = config.fields.iter().map(|field| {
    let field_name = &field.name;
    let field_type = &field.ty;

    /* Code generation */

    quote! {
      #field_name: Option<#field_type>,
    }
  });

  let builder_methods = config.fields.iter().map(|field| {
    let field_name = &field.name;
    let field_type = &field.ty;
    let with_name = format_ident!("with_{}", field_name);
    let extend_method = if is_syntax_dispatch_table(field_type)
      && let FieldDefault::Expr(expr) = &field.default
    {
      let extend_name = format_ident!("extend_{}", field_name);
      quote! {
        #[inline]
        pub fn #extend_name(
          mut self,
          extra: &[(&[crate::OreqlSyntaxKind], crate::types::SyntaxDispatchEntry)],
        ) -> Self {
          let base = self.#field_name.unwrap_or_else(|| #expr);
          self.#field_name = Some(base.extend(extra));
          self
        }
      }
    } else {
      quote! {}
    };

    /* Code generation */

    quote! {
      #[inline]
      pub fn #with_name(mut self, #field_name: #field_type) -> Self {
        self.#field_name = Some(#field_name);
        self
      }
      #extend_method
    }
  });

  /* Field initialization and dependency recomputation in build() (topologically sorted) */

  let ordered_indices = match topo_sort_fields(&config.fields) {
    Ok(indices) => indices,
    Err(err) => return err.to_compile_error().into(),
  };

  let build_bindings = ordered_indices.iter().map(|&index| {
    let field = &config.fields[index];
    let field_name = &field.name;
    match &field.default {
      FieldDefault::Expr(expr) => quote! {
        let #field_name = self.#field_name.unwrap_or_else(|| #expr);
      },
      FieldDefault::Computed { dependencies, body } => quote! {
        let #field_name = self.#field_name.unwrap_or_else(|| {
          #( let #dependencies = &#dependencies; )*
          #body
        });
      },
    }
  });

  let field_names: Vec<_> = config.fields.iter().map(|field| &field.name).collect();
  let clone_fields = field_names.iter().map(|field_name| {
    quote! { #field_name: self.#field_name.clone(), }
  });
  let builder_default_fields = field_names.iter().map(|field_name| {
    quote! { #field_name: None, }
  });

  /* Code generation */

  quote! {
    #(#attrs)*
    #vis struct #name #generics #where_clause {
      #(#struct_fields)*
      #marker_field
    }

    impl #impl_generics Clone for #name #ty_generics #where_clause {
      fn clone(&self) -> Self {
        Self {
          #(#clone_fields)*
          #marker_init
        }
      }
    }

    impl #impl_generics Default for #name #ty_generics #where_clause {
      fn default() -> Self {
        Self::builder().build()
      }
    }

    impl #impl_generics #name #ty_generics #where_clause {
      #[inline]
      pub fn builder() -> #builder_name #ty_generics {
        #builder_name::default()
      }
    }

    #[doc(hidden)]
    #vis struct #builder_name #generics #where_clause {
      #(#builder_fields)*
      #marker_field
    }

    impl #impl_generics Default for #builder_name #ty_generics #where_clause {
      fn default() -> Self {
        Self {
          #(#builder_default_fields)*
          #marker_init
        }
      }
    }

    impl #impl_generics #builder_name #ty_generics #where_clause {
      #(#builder_methods)*

      pub fn build(self) -> #name #ty_generics {
        #(#build_bindings)*
        #name {
          #(#field_names,)*
          #marker_init
        }
      }
    }
  }
  .into()
}

/// Topologically sort config fields so every computed field is initialized after its dependencies
fn topo_sort_fields(fields: &[ConfigField]) -> syn::Result<Vec<usize>> {
  let count = fields.len();
  let mut name_to_index = HashMap::with_capacity(count);
  for (index, field) in fields.iter().enumerate() {
    name_to_index.insert(field.name.to_string(), index);
  }

  let mut in_degree = vec![0usize; count];
  let mut dependents = vec![Vec::new(); count];
  for (index, field) in fields.iter().enumerate() {
    if let FieldDefault::Computed { dependencies, .. } = &field.default {
      for dependency in dependencies {
        let Some(&dependency_index) = name_to_index.get(&dependency.to_string()) else {
          return Err(syn::Error::new(
            dependency.span(),
            format!(
              "unknown dependency `{}` in dialect config",
              dependency
            ),
          ));
        };
        in_degree[index] += 1;
        dependents[dependency_index].push(index);
      }
    }
  }

  let mut queue: VecDeque<usize> = (0..count).filter(|&index| in_degree[index] == 0).collect();
  let mut ordered = Vec::with_capacity(count);
  while let Some(index) = queue.pop_front() {
    ordered.push(index);
    for &dependent in &dependents[index] {
      in_degree[dependent] -= 1;
      if in_degree[dependent] == 0 {
        queue.push_back(dependent);
      }
    }
  }

  if ordered.len() != count {
    let cycle_field = (0..count)
      .find(|&index| in_degree[index] > 0)
      .map(|index| &fields[index].name)
      .unwrap();
    return Err(syn::Error::new(
      cycle_field.span(),
      format!(
        "dependency cycle involving `{}` in dialect config",
        cycle_field
      ),
    ));
  }

  Ok(ordered)
}

fn is_syntax_dispatch_table(ty: &syn::Type) -> bool {
  matches!(
    ty,
    syn::Type::Path(path)
      if path
        .path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "SyntaxDispatchTable")
  )
}
