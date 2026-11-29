mod collect;
mod parse;

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use std::collections::HashSet;

use crate::utils::pascal_to_snake;
use collect::{GroupInfo, NodeInfo, collect};
use parse::{FieldCardinality, SyntaxInput};

/// Whether a field references a group or a specific variant
enum FieldKind {
  Group,
  Variant,
}

/// Generate the SyntaxKind enum, group predicates, and typed wrappers
pub fn define_syntax_variant_impl(input: TokenStream) -> TokenStream {
  let input = syn::parse_macro_input!(input as SyntaxInput);
  let enum_name = &input.name;
  let visibility = &input.visibility;
  let enum_attrs = &input.attrs;

  let collected = collect(&input.children);

  let group_names: HashSet<String> = collected
    .groups
    .iter()
    .map(|group| group.name.to_string())
    .collect();

  let enum_variants = collected.variants.iter().map(|(attrs, name)| {
    quote! { #(#attrs)* #name, }
  });

  let group_predicates = collected.groups.iter().map(|group| {
    let predicate = group_predicate_name(&group.name);
    let attrs = &group.attrs;
    let variants = &group.variant_names;
    quote! {
      #(#attrs)*
      #[inline]
      #visibility const fn #predicate(self) -> bool {
        matches!(self, #(Self::#variants)|*)
      }
    }
  });

  let group_structs = collected
    .groups
    .iter()
    .map(|group| generate_group_struct(visibility, group));
  let variant_structs = collected
    .nodes
    .iter()
    .map(|node| generate_variant_struct(enum_name, visibility, node, &group_names));

  quote! {
    #(#enum_attrs)*
    #visibility enum #enum_name {
      #(#enum_variants)*
    }

    impl #enum_name {
      #(#group_predicates)*
    }

    #(#group_structs)*
    #(#variant_structs)*
  }
  .into()
}

/// Generate the shared AstNode trait impl that delegates to from_syntax
fn generate_ast_node_impl(struct_name: &syn::Ident) -> proc_macro2::TokenStream {
  quote! {
    impl<'a> ::oreql_lang::AstNode<'a> for #struct_name<'a> {
      #[inline]
      fn cast(node: ::oreql_lang::OreqlSyntaxNode, tree: &'a ::oreql_lang::SyntaxTree) -> Option<Self> {
        Self::from_syntax(tree, node)
      }

      #[inline]
      fn syntax(&self) -> ::oreql_lang::OreqlSyntaxNode {
        self.node
      }

      #[inline]
      fn tree(&self) -> &'a ::oreql_lang::SyntaxTree {
        self.tree
      }
    }
  }
}

/// Generate the struct definition with node and tree fields
fn generate_struct_definition(
  visibility: &syn::Visibility,
  struct_name: &syn::Ident,
  attrs: &[syn::Attribute],
) -> proc_macro2::TokenStream {
  quote! {
    #(#attrs)*
    #[derive(Clone, Copy)]
    #visibility struct #struct_name<'a> {
      node: ::oreql_lang::OreqlSyntaxNode,
      tree: &'a ::oreql_lang::SyntaxTree,
    }
  }
}

/// Generate a typed wrapper struct for a group with predicate-based from_syntax
fn generate_group_struct(
  visibility: &syn::Visibility,
  group: &GroupInfo,
) -> proc_macro2::TokenStream {
  let struct_name = &group.name;
  let predicate = group_predicate_name(struct_name);
  let struct_definition = generate_struct_definition(visibility, struct_name, &group.attrs);
  let ast_node_impl = generate_ast_node_impl(struct_name);

  quote! {
    #struct_definition

    impl<'a> #struct_name<'a> {
      #[inline]
      #visibility fn from_syntax(tree: &'a ::oreql_lang::SyntaxTree, node: ::oreql_lang::OreqlSyntaxNode) -> Option<Self> {
        if node.kind(tree).#predicate() {
          Some(Self { node, tree })
        } else {
          None
        }
      }
    }

    #ast_node_impl
  }
}

/// Generate a typed wrapper struct for a variant with equality-based from_syntax and child accessors
fn generate_variant_struct(
  enum_name: &syn::Ident,
  visibility: &syn::Visibility,
  node: &NodeInfo,
  group_names: &HashSet<String>,
) -> proc_macro2::TokenStream {
  let name = &node.name;
  let struct_definition = generate_struct_definition(visibility, name, &[]);
  let ast_node_impl = generate_ast_node_impl(name);

  let mut last_scalar_by_kind: std::collections::HashMap<String, &syn::Ident> =
    std::collections::HashMap::new();
  let accessors = node.fields.iter().map(|field| {
    let key = field.kind.to_string();
    let field_kind = if group_names.contains(&key) {
      FieldKind::Group
    } else {
      FieldKind::Variant
    };

    match field.cardinality {
      FieldCardinality::Vec => {
        let previous = last_scalar_by_kind.remove(&key);
        generate_vec_accessor(
          visibility,
          enum_name,
          &field.name,
          &field.kind,
          &field_kind,
          previous,
        )
      }
      FieldCardinality::Scalar => {
        let previous = last_scalar_by_kind.insert(key, &field.name);
        generate_scalar_accessor(
          visibility,
          enum_name,
          &field.name,
          &field.kind,
          &field_kind,
          previous,
        )
      }
    }
  });

  quote! {
    #struct_definition

    impl<'a> #name<'a> {
      #[inline]
      #visibility fn from_syntax(tree: &'a ::oreql_lang::SyntaxTree, node: ::oreql_lang::OreqlSyntaxNode) -> Option<Self> {
        if node.kind(tree) == ::oreql_lang::#enum_name::#name {
          Some(Self { node, tree })
        } else {
          None
        }
      }

      #(#accessors)*
    }

    #ast_node_impl
  }
}

/// Generate accessor for a scalar field, returns Option<TypedStruct>
fn generate_scalar_accessor(
  visibility: &syn::Visibility,
  enum_name: &syn::Ident,
  field_name: &syn::Ident,
  child_kind: &syn::Ident,
  field_kind: &FieldKind,
  previous_field: Option<&syn::Ident>,
) -> proc_macro2::TokenStream {
  let advance_past_previous = previous_field.map(|previous| {
    quote! {
      if let Some(previous) = self.#previous() {
        for child in children.by_ref() {
          if child == previous.node {
            break;
          }
        }
      }
    }
  });

  match field_kind {
    FieldKind::Group => {
      if let Some(advance) = advance_past_previous {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> Option<#child_kind<'a>> {
            let mut children = self.node.children(self.tree);
            #advance
            children.find_map(|child| #child_kind::from_syntax(self.tree, child))
          }
        }
      } else {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> Option<#child_kind<'a>> {
            self.node.children(self.tree)
              .find_map(|child| #child_kind::from_syntax(self.tree, child))
          }
        }
      }
    }
    FieldKind::Variant => {
      if let Some(advance) = advance_past_previous {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> Option<#child_kind<'a>> {
            let mut children = self.node.children(self.tree);
            #advance
            children
              .find(|child| child.kind(self.tree) == ::oreql_lang::#enum_name::#child_kind)
              .map(|child| #child_kind { node: child, tree: self.tree })
          }
        }
      } else {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> Option<#child_kind<'a>> {
            self.node.first_child_of_kind(self.tree, ::oreql_lang::#enum_name::#child_kind)
              .map(|child| #child_kind { node: child, tree: self.tree })
          }
        }
      }
    }
  }
}

/// Generate accessor for a Vec field, returns impl Iterator<Item = TypedStruct>
fn generate_vec_accessor(
  visibility: &syn::Visibility,
  enum_name: &syn::Ident,
  field_name: &syn::Ident,
  child_kind: &syn::Ident,
  field_kind: &FieldKind,
  previous_field: Option<&syn::Ident>,
) -> proc_macro2::TokenStream {
  let advance_past_previous = previous_field.map(|previous| {
    quote! {
      if let Some(previous) = self.#previous() {
        for child in children.by_ref() {
          if child == previous.node {
            break;
          }
        }
      }
    }
  });

  match field_kind {
    FieldKind::Group => {
      if let Some(advance) = advance_past_previous {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> impl Iterator<Item = #child_kind<'a>> + '_ {
            let mut children = self.node.children(self.tree);
            #advance
            children.filter_map(|child| #child_kind::from_syntax(self.tree, child))
          }
        }
      } else {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> impl Iterator<Item = #child_kind<'a>> + '_ {
            self.node.children(self.tree)
              .filter_map(|child| #child_kind::from_syntax(self.tree, child))
          }
        }
      }
    }
    FieldKind::Variant => {
      if let Some(advance) = advance_past_previous {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> impl Iterator<Item = #child_kind<'a>> + '_ {
            let mut children = self.node.children(self.tree);
            #advance
            children
              .filter(move |child| child.kind(self.tree) == ::oreql_lang::#enum_name::#child_kind)
              .map(|child| #child_kind { node: child, tree: self.tree })
          }
        }
      } else {
        quote! {
          #[inline]
          #visibility fn #field_name(&self) -> impl Iterator<Item = #child_kind<'a>> + '_ {
            self.node.children(self.tree)
              .filter(move |child| child.kind(self.tree) == ::oreql_lang::#enum_name::#child_kind)
              .map(|child| #child_kind { node: child, tree: self.tree })
          }
        }
      }
    }
  }
}

/// Derive the is_* predicate method name from a PascalCase group name
fn group_predicate_name(group_name: &syn::Ident) -> syn::Ident {
  format_ident!("is_{}", pascal_to_snake(&group_name.to_string()))
}
