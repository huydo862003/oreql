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
  let builder_name = format_ident!("__{}Builder", name);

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

    /* Code generation */

    quote! {
      #[inline]
      pub fn #with_name(mut self, #field_name: #field_type) -> Self {
        self.#field_name = Some(#field_name);
        self
      }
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

  let field_names = config.fields.iter().map(|field| &field.name);

  /* Code generation */

  quote! {
    #(#attrs)*
    #[derive(Clone)]
    #vis struct #name {
      #(#struct_fields)*
    }

    impl Default for #name {
      fn default() -> Self {
        Self::builder().build()
      }
    }

    impl #name {
      #[inline]
      pub fn builder() -> #builder_name {
        #builder_name::default()
      }
    }

    #[doc(hidden)]
    #[derive(Default)]
    #vis struct #builder_name {
      #(#builder_fields)*
    }

    impl #builder_name {
      #(#builder_methods)*

      pub fn build(self) -> #name {
        #(#build_bindings)*
        #name {
          #(#field_names,)*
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
            format!("unknown dependency `{}` in dialect config", dependency),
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
