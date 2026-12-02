mod handlers;
#[cfg(test)]
mod tests;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::{DataTypeConfig, ExpressionConfig, IdentifierConfig};
use crate::dialects::parse::context::ParserContext;
use crate::types::{Associativity, SyntaxKindSet};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// Check if a token kind can be used as an identifier
  #[inline]
  pub fn is_identifier(kind: OreqlSyntaxKind, allowed: &SyntaxKindSet) -> bool {
    kind == OreqlSyntaxKind::Identifier || allowed.contains(kind)
  }

  /// Parse a dotted name reference, e.g `a.b.c`
  fn parse_reference<D: DialectParser>(
    &mut self,
    allowed: &SyntaxKindSet,
    node_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node();
    if Self::is_identifier(self.next_significant_kind::<D>(), allowed) {
      self.eat_next_significant_token::<D>();
      while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
        if Self::is_identifier(self.next_significant_kind::<D>(), allowed) {
          self.eat_next_significant_token::<D>();
        } else {
          let start = self
            .peek_next_significant_token::<D>()
            .string
            .start_byte_offset;
          let end = self
            .peek_next_significant_token::<D>()
            .string
            .end_byte_offset;
          self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
          break;
        }
      }
    } else {
      let start = self
        .peek_next_significant_token::<D>()
        .string
        .start_byte_offset;
      let end = self
        .peek_next_significant_token::<D>()
        .string
        .end_byte_offset;
      self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
    }
    self.builder.finish_node(node_kind);
  }

  /// [Backbone] Parse a single identifier (or allowed unquoted identifier keyword), emitting `ExpectedIdentifier` on failure
  #[inline]
  pub fn parse_identifier<D: DialectParser>(&mut self, config: &IdentifierConfig) {
    let peek = self.peek_next_significant_token::<D>();
    let kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if Self::is_identifier(kind, config.allowed_unquoted) {
      self.eat_next_significant_token::<D>();
    } else {
      self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
    }
  }

  /// [Backbone] Parse a dotted table reference, e.g `db.schema.table`
  #[inline]
  pub fn parse_table_reference<D: DialectParser>(&mut self, config: &IdentifierConfig) {
    self.parse_reference::<D>(config.allowed_unquoted, OreqlSyntaxKind::TableReference);
  }

  /// [Backbone] Parse a dotted type reference, e.g `schema.my_type`
  #[inline]
  pub fn parse_type_reference<D: DialectParser>(&mut self, config: &IdentifierConfig) {
    self.parse_reference::<D>(config.allowed_unquoted, OreqlSyntaxKind::TypeReference);
  }

  /// [Backbone] Parse a SQL data type, e.g `INT`, `VARCHAR(255)`, `DECIMAL(10, 2)`, `ARRAY<INT>`, `INT[]`
  #[inline]
  pub fn parse_data_type<D: DialectParser>(&mut self, config: &DataTypeConfig) {
    self.builder.start_node();

    let peek = self.peek_next_significant_token::<D>();
    let kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if config.data_type_keywords.contains(kind)
      || Self::is_identifier(kind, config.allowed_unquoted)
    {
      self.eat_next_significant_token::<D>();
      // Qualified custom type name, e.g `schema.my_enum`
      while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
        D::parse_identifier(self);
      }

      // Optional parenthesized type parameters, e.g `VARCHAR(255)`, `DECIMAL(10, 2)`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        self.builder.start_node();
        self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::LParen, OreqlSyntaxKind::RParen);
        self.builder.finish_node(OreqlSyntaxKind::DataTypeParameter);
      }

      // Optional angle-bracket type parameters, e.g `ARRAY<INT>`, `MAP<TEXT, INT>`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Lt) {
        self.builder.start_node();
        self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::Lt, OreqlSyntaxKind::Gt);
        self.builder.finish_node(OreqlSyntaxKind::DataTypeParameter);
      }

      // Optional array suffix `[]`
      while self.eat_if::<D>(OreqlSyntaxKind::LBracket) {
        self.eat_if::<D>(OreqlSyntaxKind::RBracket);
      }
    } else {
      self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
    }

    self.builder.finish_node(OreqlSyntaxKind::DataType);
  }

  /// [Backbone] Parse a SQL expression using Pratt parsing
  #[inline]
  pub fn parse_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_expression_binding_power::<D>(config, 0);
  }

  /// Check whether a token kind is at an expression boundary (cannot continue the expression)
  #[inline]
  fn is_expression_boundary(kind: OreqlSyntaxKind) -> bool {
    matches!(
      kind,
      OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::RBracket
        | OreqlSyntaxKind::RBrace
        | OreqlSyntaxKind::Comma
    )
  }

  /// Parse an expression with a minimum binding power (Pratt core)
  pub fn parse_expression_binding_power<D: DialectParser>(
    &mut self,
    config: &ExpressionConfig,
    min_binding_power: u8,
  ) {
    let checkpoint = self.builder.checkpoint();

    // Parse left-hand side (prefix operator, keyword atom, or plain atom)
    let kind = self.next_significant_kind::<D>();
    if Self::is_expression_boundary(kind) {
      let start = self
        .peek_next_significant_token::<D>()
        .string
        .start_byte_offset;
      let end = self
        .peek_next_significant_token::<D>()
        .string
        .end_byte_offset;
      self.emit_error(OreqlDiagnosticKind::ExpectedExpression, start, end);
      return;
    } else if let Some(prefix_operator) = config.prefix_operators.get(&kind) {
      let power = prefix_operator.precedence;
      self.builder.start_node(); // UnaryExpression
      self.builder.start_node(); // Operator
      self.eat_next_significant_token::<D>();
      self.builder.finish_node(OreqlSyntaxKind::Operator);
      self.parse_expression_binding_power::<D>(config, power);
      self.builder.finish_node(OreqlSyntaxKind::UnaryExpression);
    } else if let Some((entry, _)) = config.prefix_atoms.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self, config);
      }
    } else {
      self.parse_atom::<D>(config);
    }

    // Extend with infix and postfix operators while binding power allows
    loop {
      let kind = self.next_significant_kind::<D>();

      if Self::is_expression_boundary(kind) {
        break;
      }

      // Infix operators (symbol and keyword)
      if let Some((entry, matched_count)) = config
        .infix_operators
        .match_prefix::<D>(self)
        .filter(|(entry, _)| entry.precedence >= min_binding_power)
      {
        self.builder.start_node_at(checkpoint);
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self, config);
        } else {
          self.builder.start_node(); // Operator
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
          self.builder.finish_node(OreqlSyntaxKind::Operator);
          let right_power = match entry.associativity {
            Some(Associativity::Right) => entry.precedence,
            _ => entry.precedence + 1,
          };
          self.parse_expression_binding_power::<D>(config, right_power);
          self.builder.finish_node(OreqlSyntaxKind::BinaryExpression);
        }
        continue;
      }

      // Postfix operators
      if let Some(postfix_operator) = config.postfix_operators.get(&kind) {
        if postfix_operator.precedence < min_binding_power {
          break;
        }
        self.builder.start_node_at(checkpoint);
        if let Some(parse_fn) = postfix_operator.parse_fn {
          parse_fn(self, config);
        } else {
          match kind {
            OreqlSyntaxKind::LParen => {
              self.parse_function_call_args::<D>(config);
              self.builder.finish_node(OreqlSyntaxKind::FunctionCall);
            }
            OreqlSyntaxKind::LBracket => {
              self.eat_next_significant_token::<D>(); // [
              self.parse_expression_binding_power::<D>(config, 0);
              self.expect::<D>(
                OreqlSyntaxKind::RBracket,
                OreqlDiagnosticKind::ExpectedToken { expected: "]" },
              );
              self.builder.finish_node(OreqlSyntaxKind::BracketExpression);
            }
            // Arrow `->` and fat arrow `=>` for lambda / JSON access
            OreqlSyntaxKind::Arrow | OreqlSyntaxKind::FatArrow => {
              self.eat_next_significant_token::<D>();
              self.parse_expression_binding_power::<D>(config, postfix_operator.precedence);
              self.builder.finish_node(OreqlSyntaxKind::LambdaExpression);
            }
            _ => {
              // Unknown postfix - undo the start_node_at by finishing immediately
              self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
              break;
            }
          }
        }
        continue;
      }

      break;
    }
  }

  /// Parse an atom (literal, identifier, column reference, paren expression, star, placeholder)
  fn parse_atom<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    let kind = self.next_significant_kind::<D>();
    match kind {
      // Numeric literal
      OreqlSyntaxKind::Number => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
      }
      // String literal
      OreqlSyntaxKind::String => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::StringLiteral);
      }
      // Boolean literals
      OreqlSyntaxKind::KeywordTrue | OreqlSyntaxKind::KeywordFalse => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::BooleanLiteral);
      }
      // NULL literal
      OreqlSyntaxKind::KeywordNull => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::NullLiteral);
      }
      // Star expression
      OreqlSyntaxKind::Star => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::StarExpression);
      }
      // Placeholder `?`
      OreqlSyntaxKind::Question => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self
          .builder
          .finish_node(OreqlSyntaxKind::PlaceholderExpression);
      }
      // Parenthesized expression
      OreqlSyntaxKind::LParen => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // (
        if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
          self.parse_expression_binding_power::<D>(config, 0);
        }
        self.expect::<D>(
          OreqlSyntaxKind::RParen,
          OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        );
        self.builder.finish_node(OreqlSyntaxKind::ParenExpression);
      }
      // Identifier, function keyword, or column reference (possibly dotted, possibly qualified star `t.*`)
      _ if Self::is_identifier(kind, config.allowed_unquoted)
        || config.function_tokens.contains(kind) =>
      {
        let column_checkpoint = self.builder.checkpoint();
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
          if self.next_significant_kind::<D>() == OreqlSyntaxKind::Star {
            self.builder.finish_node(OreqlSyntaxKind::ColumnReference);
            self.builder.start_node_at(column_checkpoint);
            self.eat_next_significant_token::<D>(); // *
            self
              .builder
              .finish_node(OreqlSyntaxKind::QualifiedStarExpression);
            return;
          }
          if Self::is_identifier(self.next_significant_kind::<D>(), config.allowed_unquoted) {
            self.eat_next_significant_token::<D>();
          } else {
            let start = self
              .peek_next_significant_token::<D>()
              .string
              .start_byte_offset;
            let end = self
              .peek_next_significant_token::<D>()
              .string
              .end_byte_offset;
            self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
            break;
          }
        }
        self.builder.finish_node(OreqlSyntaxKind::ColumnReference);
      }
      // Unrecognized token in atom position - emit error without consuming
      _ => {
        let start = self
          .peek_next_significant_token::<D>()
          .string
          .start_byte_offset;
        let end = self
          .peek_next_significant_token::<D>()
          .string
          .end_byte_offset;
        self.emit_error(OreqlDiagnosticKind::UnexpectedToken, start, end);
      }
    }
  }

  /// Parse function call arguments `(arg1, arg2, ...)`
  fn parse_function_call_args<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.eat_next_significant_token::<D>(); // (
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_expression_binding_power::<D>(config, 0);
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        self.parse_expression_binding_power::<D>(config, 0);
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// Consume a balanced pair of delimiters (`open` .. `close`)
  /// TODO: remove once full type-parameter parsing is implemented
  fn eat_balanced_delimiters<D: DialectParser>(
    &mut self,
    open: OreqlSyntaxKind,
    close: OreqlSyntaxKind,
  ) {
    self.eat_next_significant_token::<D>(); // consume `open`
    let mut depth = 1usize;
    while depth > 0 {
      let next = self.next_significant_kind::<D>();
      if next == OreqlSyntaxKind::Eof {
        break;
      }
      if next == open {
        depth += 1;
      } else if next == close {
        depth -= 1;
      }
      self.eat_next_significant_token::<D>();
    }
  }
}
