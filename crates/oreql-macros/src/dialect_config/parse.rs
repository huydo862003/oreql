use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Block, Expr, Ident, Token, Type, Visibility};

mod custom_keywords {
  syn::custom_keyword!(from);
}

pub struct DeriveParam {
  pub name: Ident,
  pub ty: Type,
  pub default_expr: Expr,
}

pub struct DeriveFn {
  pub params: Vec<DeriveParam>,
  pub body: Block,
}

pub struct ConfigItem {
  pub attrs: Vec<Attribute>,
  pub visibility: Visibility,
  pub name: Ident,
  pub inner_type: Type,
  pub from_type: Option<Type>,
  pub default_expression: Option<Expr>,
  pub derive_fn: Option<DeriveFn>,
}

pub struct ConfigInput {
  pub items: Vec<ConfigItem>,
}

impl Parse for ConfigInput {
  fn parse(input: ParseStream) -> syn::Result<Self> {
    let mut items = Vec::new();
    while !input.is_empty() {
      let attrs = input.call(Attribute::parse_outer)?;
      let visibility: Visibility = input.parse()?;
      input.parse::<Token![struct]>()?;
      let name: Ident = input.parse()?;

      let content;
      syn::parenthesized!(content in input);
      let inner_type: Type = content.parse()?;

      let from_type = if input.peek(custom_keywords::from) {
        input.parse::<custom_keywords::from>()?;
        Some(input.parse::<Type>()?)
      } else {
        None
      };

      input.parse::<Token![=]>()?;
      let (default_expression, derive_fn) = if input.peek(Token![fn]) {
        input.parse::<Token![fn]>()?;
        let params_content;
        syn::parenthesized!(params_content in input);
        let mut params = Vec::new();
        while !params_content.is_empty() {
          let param_name: Ident = params_content.parse()?;
          params_content.parse::<Token![:]>()?;
          let ty: Type = params_content.parse()?;
          params_content.parse::<Token![=]>()?;
          let default_expr: Expr = params_content.parse()?;
          params.push(DeriveParam {
            name: param_name,
            ty,
            default_expr,
          });
          if params_content.peek(Token![,]) {
            params_content.parse::<Token![,]>()?;
          } else {
            break;
          }
        }
        let body: Block = input.parse()?;
        (None, Some(DeriveFn { params, body }))
      } else {
        (Some(input.parse::<Expr>()?), None)
      };
      input.parse::<Token![;]>()?;

      items.push(ConfigItem {
        attrs,
        visibility,
        name,
        inner_type,
        from_type,
        default_expression,
        derive_fn,
      });
    }
    Ok(ConfigInput { items })
  }
}
