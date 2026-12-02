use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Block, Expr, Generics, Ident, Token, Type, Visibility};

pub enum FieldDefault {
  /// `= expr`
  Expr(Expr),
  /// `= fn(dep1, dep2) { body }`
  Computed {
    dependencies: Vec<Ident>,
    body: Block,
  },
}

pub struct ConfigField {
  pub attrs: Vec<Attribute>,
  pub visibility: Visibility,
  pub name: Ident,
  pub ty: Type,
  pub default: FieldDefault,
}

pub struct ConfigStruct {
  pub attrs: Vec<Attribute>,
  pub visibility: Visibility,
  pub name: Ident,
  pub generics: Generics,
  pub fields: Vec<ConfigField>,
}

impl Parse for ConfigStruct {
  fn parse(input: ParseStream) -> syn::Result<Self> {
    let attrs = input.call(Attribute::parse_outer)?;
    let visibility: Visibility = input.parse()?;
    input.parse::<Token![struct]>()?;
    let name: Ident = input.parse()?;
    let mut generics: Generics = input.parse()?;
    generics.where_clause = input.parse()?;

    let content;
    syn::braced!(content in input);

    let mut fields = Vec::new();
    while !content.is_empty() {
      let field_attrs = content.call(Attribute::parse_outer)?;
      let field_vis: Visibility = content.parse()?;
      let field_name: Ident = content.parse()?;
      content.parse::<Token![:]>()?;
      let ty: Type = content.parse()?;
      content.parse::<Token![=]>()?;

      let default = if content.peek(Token![fn]) {
        content.parse::<Token![fn]>()?;
        let params_content;
        syn::parenthesized!(params_content in content);
        let mut deps = Vec::new();
        while !params_content.is_empty() {
          let dep: Ident = params_content.parse()?;
          deps.push(dep);
          if params_content.peek(Token![,]) {
            params_content.parse::<Token![,]>()?;
          } else {
            break;
          }
        }
        let body: Block = content.parse()?;
        FieldDefault::Computed {
          dependencies: deps,
          body,
        }
      } else {
        FieldDefault::Expr(content.parse()?)
      };

      if content.peek(Token![,]) {
        content.parse::<Token![,]>()?;
      }

      fields.push(ConfigField {
        attrs: field_attrs,
        visibility: field_vis,
        name: field_name,
        ty,
        default,
      });
    }

    Ok(ConfigStruct {
      attrs,
      visibility,
      name,
      generics,
      fields,
    })
  }
}
