use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, Token, Type, Visibility, braced};

/// How a field's type was declared
#[derive(Clone)]
pub enum FieldCardinality {
  /// Bare `T` or `Option<T>`, accessor returns `Option<T>`
  Scalar,
  /// `Vec<T>`, accessor returns iterator
  Vec,
}

/// A child field declaration on a node variant
#[derive(Clone)]
pub struct NodeField {
  pub name: Ident,
  pub kind: Ident,
  pub cardinality: FieldCardinality,
}

/// A leaf variant (token or node), optionally with child fields
pub struct EnumVariant {
  pub attrs: Vec<Attribute>,
  pub name: Ident,
  pub fields: Vec<NodeField>,
}

/// A named group
pub struct KindGroup {
  pub attrs: Vec<Attribute>,
  pub name: Ident,
  pub children: Vec<SyntaxItem>,
}

/// Either a group or a leaf variant
pub enum SyntaxItem {
  Group(KindGroup),
  Variant(EnumVariant),
}

/// The full input to the macro
pub struct SyntaxInput {
  pub attrs: Vec<Attribute>,
  pub visibility: Visibility,
  pub name: Ident,
  pub children: Vec<SyntaxItem>,
}

impl Parse for SyntaxInput {
  fn parse(input: ParseStream) -> syn::Result<Self> {
    let attrs = input.call(Attribute::parse_outer)?;
    let visibility: Visibility = input.parse()?;
    input.parse::<Token![enum]>()?;
    let name: Ident = input.parse()?;
    let content;
    braced!(content in input);
    let children = parse_items(&content)?;
    Ok(SyntaxInput {
      attrs,
      visibility,
      name,
      children,
    })
  }
}

/// Peek ahead to check if the next item is a group declaration
fn is_group_next(input: ParseStream) -> bool {
  let fork = input.fork();
  let _ = fork.call(Attribute::parse_outer);
  fork.parse::<Ident>().is_ok_and(|ident| ident == "group")
}

/// Parse a sequence of groups and variants inside braces
fn parse_items(content: ParseStream) -> syn::Result<Vec<SyntaxItem>> {
  let mut items = Vec::new();
  while !content.is_empty() {
    if is_group_next(content) {
      items.push(SyntaxItem::Group(parse_group(content)?));
    } else {
      let mut variant = parse_variant(content)?;
      let mut group_names = Vec::new();
      let mut remaining_attrs = Vec::new();
      for attr in variant.attrs.drain(..) {
        if attr.path().is_ident("group") {
          let idents = attr
            .parse_args_with(syn::punctuated::Punctuated::<Ident, Token![,]>::parse_terminated)?;
          group_names.extend(idents);
        } else {
          remaining_attrs.push(attr);
        }
      }
      variant.attrs = remaining_attrs;
      let mut item = SyntaxItem::Variant(variant);
      for group_name in group_names.into_iter().rev() {
        item = SyntaxItem::Group(KindGroup {
          attrs: Vec::new(),
          name: group_name,
          children: vec![item],
        });
      }
      items.push(item);
    }
  }
  Ok(items)
}

/// Parse a variant with optional { field: Type, ... } block
fn parse_variant(input: ParseStream) -> syn::Result<EnumVariant> {
  let attrs = input.call(Attribute::parse_outer)?;
  let name: Ident = input.parse()?;

  let mut fields = Vec::new();

  if input.peek(syn::token::Brace) {
    let content;
    braced!(content in input);
    while !content.is_empty() {
      let field_name: Ident = content.parse()?;
      content.parse::<Token![:]>()?;
      let field_type: Type = content.parse()?;

      let (kind, cardinality) = extract_kind(&field_type);
      fields.push(NodeField {
        name: field_name,
        kind,
        cardinality,
      });

      if !content.is_empty() {
        content.parse::<Token![,]>()?;
      }
    }
  }

  if !input.is_empty() && input.peek(Token![,]) {
    input.parse::<Token![,]>()?;
  }

  Ok(EnumVariant {
    attrs,
    name,
    fields,
  })
}

/// Parse `group Name [, Name2, ...] { ... }` block
fn parse_group(input: ParseStream) -> syn::Result<KindGroup> {
  let attrs = input.call(Attribute::parse_outer)?;
  let keyword: Ident = input.parse()?;
  if keyword != "group" {
    return Err(syn::Error::new(
      keyword.span(),
      "expected `group`",
    ));
  }
  let mut names = vec![input.parse::<Ident>()?];
  while input.peek(Token![,]) {
    input.parse::<Token![,]>()?;
    names.push(input.parse::<Ident>()?);
  }
  let content;
  braced!(content in input);
  let children = parse_items(&content)?;
  let mut iter = names.into_iter().rev();
  let last_name = iter.next().unwrap();
  let mut group = KindGroup {
    attrs: if iter.len() == 0 {
      attrs.clone()
    } else {
      Vec::new()
    },
    name: last_name,
    children,
  };
  let total = iter.len();
  for (i, name) in iter.enumerate() {
    group = KindGroup {
      attrs: if i + 1 == total {
        attrs.clone()
      } else {
        Vec::new()
      },
      name,
      children: vec![SyntaxItem::Group(group)],
    };
  }
  Ok(group)
}

/// Extract the kind ident and cardinality from a field type
fn extract_kind(ty: &Type) -> (Ident, FieldCardinality) {
  match ty {
    Type::Path(path) => {
      let segment = path.path.segments.last().unwrap();
      let name = segment.ident.to_string();

      if name == "Option"
        && let syn::PathArguments::AngleBracketed(args) = &segment.arguments
        && let Some(syn::GenericArgument::Type(inner)) = args.args.first()
      {
        let (kind, cardinality) = extract_kind(inner);
        assert!(
          matches!(cardinality, FieldCardinality::Scalar),
          "Option<Vec<T>> is not allowed, use Vec<T> directly"
        );
        return (kind, FieldCardinality::Scalar);
      }

      if name == "Vec"
        && let syn::PathArguments::AngleBracketed(args) = &segment.arguments
        && let Some(syn::GenericArgument::Type(inner)) = args.args.first()
      {
        let (kind, _) = extract_kind(inner);
        return (kind, FieldCardinality::Vec);
      }

      (
        segment.ident.clone(),
        FieldCardinality::Scalar,
      )
    }
    _ => panic!("expected a path type"),
  }
}
