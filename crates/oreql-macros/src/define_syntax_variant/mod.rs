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

  let collected = match collect(&input.children) {
    Ok(collected) => collected,
    Err(err) => return err.to_compile_error().into(),
  };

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
    .map(|group| generate_group_struct(visibility, enum_name, group, &group_names));
  let variant_structs = collected
    .nodes
    .iter()
    .map(|node| generate_variant_struct(enum_name, visibility, node, &group_names));

  quote! {
    #[allow(clippy::enum_variant_names)]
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
      fn cast(node: ::oreql_lang::OreqlSyntaxNode<'a>, tree: &'a ::oreql_lang::OreqlSyntaxTree) -> Option<Self> {
        Self::from_syntax(tree, node)
      }

      #[inline]
      fn syntax(&self) -> ::oreql_lang::OreqlSyntaxNode<'a> {
        self.node
      }

      #[inline]
      fn tree(&self) -> &'a ::oreql_lang::OreqlSyntaxTree {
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
      node: ::oreql_lang::OreqlSyntaxNode<'a>,
      tree: &'a ::oreql_lang::OreqlSyntaxTree,
    }

    impl ::core::fmt::Debug for #struct_name<'_> {
      fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        formatter
          .debug_struct(stringify!(#struct_name))
          .field("node", &self.node)
          .finish()
      }
    }
  }
}

/// Generate a typed wrapper enum for a group with O(1) match-based from_syntax
fn generate_group_struct(
  visibility: &syn::Visibility,
  enum_name: &syn::Ident,
  group: &GroupInfo,
  group_names: &std::collections::HashSet<String>,
) -> proc_macro2::TokenStream {
  let group_name = &group.name;
  let attrs = &group.attrs;
  let members = &group.variant_names;

  let (nested_groups, leaf_members): (Vec<_>, Vec<_>) = members
    .iter()
    .partition(|member| group_names.contains(&member.to_string()));

  quote! {
    #[allow(clippy::enum_variant_names)]
    #(#attrs)*
    #[derive(Debug, Clone, Copy)]
    #visibility enum #group_name<'a> {
      #(#members(#members<'a>),)*
    }

    impl<'a> #group_name<'a> {
      #[inline]
      #visibility fn from_syntax(tree: &'a ::oreql_lang::OreqlSyntaxTree, node: ::oreql_lang::OreqlSyntaxNode<'a>) -> Option<Self> {
        match node.kind(tree) {
          #(
            ::oreql_lang::#enum_name::#leaf_members => Some(Self::#leaf_members(#leaf_members { node, tree })),
          )*
          _ => {
            #(
              if let Some(inner) = #nested_groups::from_syntax(tree, node) {
                return Some(Self::#nested_groups(inner));
              }
            )*
            None
          }
        }
      }
    }

    impl<'a> ::oreql_lang::AstNode<'a> for #group_name<'a> {
      #[inline]
      fn cast(node: ::oreql_lang::OreqlSyntaxNode<'a>, tree: &'a ::oreql_lang::OreqlSyntaxTree) -> Option<Self> {
        Self::from_syntax(tree, node)
      }

      #[inline]
      fn syntax(&self) -> ::oreql_lang::OreqlSyntaxNode<'a> {
        match self {
          #(Self::#members(inner) => inner.syntax(),)*
        }
      }

      #[inline]
      fn tree(&self) -> &'a ::oreql_lang::OreqlSyntaxTree {
        match self {
          #(Self::#members(inner) => inner.tree(),)*
        }
      }
    }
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
      #visibility fn from_syntax(tree: &'a ::oreql_lang::OreqlSyntaxTree, node: ::oreql_lang::OreqlSyntaxNode<'a>) -> Option<Self> {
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
          if child == ::oreql_lang::AstNode::syntax(&previous) {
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
          if child == ::oreql_lang::AstNode::syntax(&previous) {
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
