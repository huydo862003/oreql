use crate::base_dialect::{ExpressionConfig, ParserContext};

/// Associativity of a binary operator in Pratt parsing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Associativity {
  Left,
  Right,
}

/// Infix operator config for Pratt parsing
///
/// `parse_fn = None` uses the default `BinaryExpression` handler with `associativity`
/// `parse_fn = Some` delegates to the custom handler and ignores `associativity`
#[derive(Clone, Copy)]
pub struct InfixOperator {
  pub precedence: u8,
  pub associativity: Option<Associativity>,
  pub parse_fn: Option<fn(&mut ParserContext<'_>, &ExpressionConfig<'_>)>,
}

impl InfixOperator {
  /// Symbol operator with left associativity
  pub const fn left(precedence: u8) -> Self {
    Self {
      precedence,
      associativity: Some(Associativity::Left),
      parse_fn: None,
    }
  }

  /// Symbol operator with right associativity
  pub const fn right(precedence: u8) -> Self {
    Self {
      precedence,
      associativity: Some(Associativity::Right),
      parse_fn: None,
    }
  }

  /// Keyword operator with custom handler
  pub const fn handler(
    precedence: u8,
    parse_fn: fn(&mut ParserContext<'_>, &ExpressionConfig<'_>),
  ) -> Self {
    Self {
      precedence,
      associativity: None,
      parse_fn: Some(parse_fn),
    }
  }
}

/// Prefix operator config for Pratt parsing
#[derive(Clone, Copy)]
pub struct PrefixOperator {
  pub precedence: u8,
  pub parse_fn: Option<fn(&mut ParserContext<'_>, &ExpressionConfig<'_>)>,
}

impl PrefixOperator {
  pub const fn new(precedence: u8) -> Self {
    Self {
      precedence,
      parse_fn: None,
    }
  }

  /// Keyword atom with custom handler
  pub const fn handler(
    precedence: u8,
    parse_fn: fn(&mut ParserContext<'_>, &ExpressionConfig<'_>),
  ) -> Self {
    Self {
      precedence,
      parse_fn: Some(parse_fn),
    }
  }
}

/// Postfix operator config for Pratt parsing
#[derive(Clone, Copy)]
pub struct PostfixOperator {
  pub precedence: u8,
  pub parse_fn: Option<fn(&mut ParserContext<'_>, &ExpressionConfig<'_>)>,
}

impl PostfixOperator {
  pub const fn new(precedence: u8) -> Self {
    Self {
      precedence,
      parse_fn: None,
    }
  }

  pub const fn handler(
    precedence: u8,
    parse_fn: fn(&mut ParserContext<'_>, &ExpressionConfig<'_>),
  ) -> Self {
    Self {
      precedence,
      parse_fn: Some(parse_fn),
    }
  }
}
