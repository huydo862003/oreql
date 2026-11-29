/// Bitflag classifying the syntactic/semantic kind of SQL expression expected or produced
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpressionKind(u8);

impl ExpressionKind {
  pub const SCALAR: Self = Self(1 << 0);
  pub const TYPE: Self = Self(1 << 1);
  pub const TABLE: Self = Self(1 << 2);
  pub const ANY: Self = Self(Self::SCALAR.0 | Self::TYPE.0 | Self::TABLE.0);

  #[inline]
  pub const fn contains(self, other: Self) -> bool {
    (self.0 & other.0) == other.0
  }

  #[inline]
  pub const fn union(self, other: Self) -> Self {
    Self(self.0 | other.0)
  }
}

/// Associativity of a binary operator in Pratt parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Associativity {
  Left,
  Right,
}

/// Precedence, associativity, and expected operand expression kinds for an infix operator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfixOperator {
  pub precedence: u8,
  pub associativity: Associativity,
  pub left_expected: ExpressionKind,
  pub right_expected: ExpressionKind,
}

impl InfixOperator {
  pub const fn left(precedence: u8) -> Self {
    Self {
      precedence,
      associativity: Associativity::Left,
      left_expected: ExpressionKind::ANY,
      right_expected: ExpressionKind::ANY,
    }
  }

  pub const fn right(precedence: u8) -> Self {
    Self {
      precedence,
      associativity: Associativity::Right,
      left_expected: ExpressionKind::ANY,
      right_expected: ExpressionKind::ANY,
    }
  }

  pub const fn with_expected(mut self, expected: ExpressionKind) -> Self {
    self.left_expected = expected;
    self.right_expected = expected;
    self
  }

  pub const fn with_left_expected(mut self, expected: ExpressionKind) -> Self {
    self.left_expected = expected;
    self
  }

  pub const fn with_right_expected(mut self, expected: ExpressionKind) -> Self {
    self.right_expected = expected;
    self
  }
}

/// Precedence and expected operand expression kind for a prefix unary operator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrefixOperator {
  pub precedence: u8,
  pub expected: ExpressionKind,
}

impl PrefixOperator {
  pub const fn new(precedence: u8) -> Self {
    Self {
      precedence,
      expected: ExpressionKind::ANY,
    }
  }

  pub const fn with_expected(mut self, expected: ExpressionKind) -> Self {
    self.expected = expected;
    self
  }
}

/// Precedence and expected operand expression kind for a postfix unary operator
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PostfixOperator {
  pub precedence: u8,
  pub expected: ExpressionKind,
}

impl PostfixOperator {
  pub const fn new(precedence: u8) -> Self {
    Self {
      precedence,
      expected: ExpressionKind::ANY,
    }
  }

  pub const fn with_expected(mut self, expected: ExpressionKind) -> Self {
    self.expected = expected;
    self
  }
}
