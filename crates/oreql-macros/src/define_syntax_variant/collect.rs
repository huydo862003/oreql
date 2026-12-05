use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use syn::{Attribute, Ident};

use super::parse::{NodeField, SyntaxItem};

/// Collected info about a group for codegen
pub struct GroupInfo {
  pub name: Ident,
  pub attrs: Vec<Attribute>,
  pub variant_names: Vec<Ident>,
}

/// Collected info about a node variant for codegen
pub struct NodeInfo {
  pub name: Ident,
  pub fields: Vec<NodeField>,
}

/// All collected data from one traversal
pub struct CollectedSyntax {
  pub variants: Vec<(Vec<Attribute>, Ident)>,
  pub groups: Vec<GroupInfo>,
  pub nodes: Vec<NodeInfo>,
}

/// Walk the syntax tree to collect enum variants, groups, and node info
/// Groups with the same name in different locations are merged (union)
/// Collect variants, groups, and node infos, disallowing duplicate variant names
pub fn collect(items: &[SyntaxItem]) -> syn::Result<CollectedSyntax> {
  let mut result = CollectedSyntax {
    variants: Vec::new(),
    groups: Vec::new(),
    nodes: Vec::new(),
  };
  let mut seen_variants: HashSet<String> = HashSet::new();
  let mut group_index: HashMap<String, usize> = HashMap::new();
  collect_recursive(
    items,
    &mut seen_variants,
    &mut group_index,
    &mut result,
  )?;

  for group in &mut result.groups {
    let mut seen = HashSet::new();
    group
      .variant_names
      .retain(|name| seen.insert(name.to_string()));
  }

  Ok(result)
}

fn collect_recursive(
  items: &[SyntaxItem],
  seen_variants: &mut HashSet<String>,
  group_index: &mut HashMap<String, usize>,
  out: &mut CollectedSyntax,
) -> syn::Result<()> {
  for item in items {
    match item {
      SyntaxItem::Variant(variant) => {
        if !seen_variants.insert(variant.name.to_string()) {
          return Err(syn::Error::new(
            variant.name.span(),
            format!(
              "duplicate syntax variant `{}`",
              variant.name
            ),
          ));
        }
        out.variants.push((
          variant.attrs.clone(),
          variant.name.clone(),
        ));
        out.nodes.push(NodeInfo {
          name: variant.name.clone(),
          fields: variant.fields.clone(),
        });
      }
      SyntaxItem::Group(group) => {
        let mut variant_names = Vec::new();
        collect_leaf_names(&group.children, &mut variant_names);

        match group_index.entry(group.name.to_string()) {
          Entry::Occupied(entry) => {
            out.groups[*entry.get()].variant_names.extend(variant_names);
          }
          Entry::Vacant(entry) => {
            entry.insert(out.groups.len());
            out.groups.push(GroupInfo {
              name: group.name.clone(),
              attrs: group.attrs.clone(),
              variant_names,
            });
          }
        }

        collect_recursive(
          &group.children,
          seen_variants,
          group_index,
          out,
        )?;
      }
    }
  }
  Ok(())
}

fn collect_leaf_names(items: &[SyntaxItem], out: &mut Vec<Ident>) {
  for item in items {
    match item {
      SyntaxItem::Variant(variant) => out.push(variant.name.clone()),
      SyntaxItem::Group(group) => collect_leaf_names(&group.children, out),
    }
  }
}
