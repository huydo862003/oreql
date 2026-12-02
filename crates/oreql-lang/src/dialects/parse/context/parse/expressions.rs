use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::{DataTypeConfig, IdentifierConfig};
use crate::dialects::parse::context::ParserContext;
use crate::types::SyntaxKindSet;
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
    self.builder.start_node(node_kind);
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
    self.builder.start_node(OreqlSyntaxKind::DataType);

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
        self.builder.start_node(OreqlSyntaxKind::DataTypeParameter);
        self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::LParen, OreqlSyntaxKind::RParen);
        self.builder.finish_node(OreqlSyntaxKind::DataTypeParameter);
      }

      // Optional angle-bracket type parameters, e.g `ARRAY<INT>`, `MAP<TEXT, INT>`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Lt) {
        self.builder.start_node(OreqlSyntaxKind::DataTypeParameter);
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

  /// Parse a SQL expression (stub groundwork for literals, identifiers/calls, and parenthesized expressions)
  #[inline]
  pub fn parse_expression<D: DialectParser>(&mut self) {
    // TODO: full Pratt expression parser
    // Optional unary prefix operator
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Plus | OreqlSyntaxKind::Minus | OreqlSyntaxKind::KeywordNot
    ) {
      self.eat_next_significant_token::<D>();
    }

    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::LParen => {
        self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::LParen, OreqlSyntaxKind::RParen);
      }
      OreqlSyntaxKind::Eof
      | OreqlSyntaxKind::Comma
      | OreqlSyntaxKind::RParen
      | OreqlSyntaxKind::Semicolon
      | OreqlSyntaxKind::CustomStatementDelimiter => {}
      _ => {
        self.eat_next_significant_token::<D>();
        // Optional call arguments, e.g `now()`, `coalesce(a, b)`
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
          self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::LParen, OreqlSyntaxKind::RParen);
        }
      }
    }
  }

  /// Consume a balanced pair of delimiters (`open` .. `close`)
  /// TODO: remove once full expression and type-parameter parsing is implemented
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
