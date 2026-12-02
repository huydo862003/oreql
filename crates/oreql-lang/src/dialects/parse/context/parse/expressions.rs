use crate::dialects::parse::DialectParser;
use crate::dialects::parse::DialectParserConfig;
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
    let kind = self.peek_next_significant_token::<D>().kind;
    if Self::is_identifier(kind, allowed) {
      self.eat_next_significant_token::<D>();
      while self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::Dot {
        self.eat_next_significant_token::<D>();
        let after_dot_kind = self.peek_next_significant_token::<D>().kind;
        if Self::is_identifier(after_dot_kind, allowed) {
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

  /// Parse a single identifier (or allowed unquoted identifier keyword), emitting `ExpectedIdentifier` on failure
  #[inline]
  pub fn parse_identifier<D: DialectParser>(&mut self, config: &DialectParserConfig<D>) {
    let peek = self.peek_next_significant_token::<D>();
    let kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if Self::is_identifier(kind, &config.allowed_unquoted_identifier_tokens) {
      self.eat_next_significant_token::<D>();
    } else {
      self.emit_error(OreqlDiagnosticKind::ExpectedIdentifier, start, end);
    }
  }

  /// Parse a dotted table reference, e.g `db.schema.table`
  #[inline]
  pub fn parse_table_reference<D: DialectParser>(&mut self, config: &DialectParserConfig<D>) {
    self.parse_reference::<D>(
      &config.allowed_unquoted_identifier_tokens,
      OreqlSyntaxKind::TableReference,
    );
  }

  /// Parse a SQL data type, e.g `INT`, `VARCHAR(255)`, `DECIMAL(10, 2)`, `ARRAY<INT>`, `INT[]`
  #[inline]
  pub fn parse_data_type<D: DialectParser>(&mut self, config: &DialectParserConfig<D>) {
    self.builder.start_node(OreqlSyntaxKind::DataType);

    let peek = self.peek_next_significant_token::<D>();
    let kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if config.data_type_keywords.contains(kind)
      || Self::is_identifier(kind, &config.allowed_unquoted_identifier_tokens)
    {
      self.eat_next_significant_token::<D>();
      // Qualified custom type name, e.g `schema.my_enum`
      while self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::Dot {
        self.eat_next_significant_token::<D>();
        D::parse_identifier(self);
      }

      // Optional parenthesized type parameters, e.g `VARCHAR(255)`, `DECIMAL(10, 2)`
      if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::LParen {
        self.builder.start_node(OreqlSyntaxKind::DataTypeParameter);
        self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::LParen, OreqlSyntaxKind::RParen);
        self.builder.finish_node(OreqlSyntaxKind::DataTypeParameter);
      }

      // Optional angle-bracket type parameters, e.g `ARRAY<INT>`, `MAP<TEXT, INT>`
      if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::Lt {
        self.builder.start_node(OreqlSyntaxKind::DataTypeParameter);
        self.eat_balanced_delimiters::<D>(OreqlSyntaxKind::Lt, OreqlSyntaxKind::Gt);
        self.builder.finish_node(OreqlSyntaxKind::DataTypeParameter);
      }

      // Optional array suffix `[]`
      while self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::LBracket {
        self.eat_next_significant_token::<D>();
        if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::RBracket {
          self.eat_next_significant_token::<D>();
        }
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
      self.peek_next_significant_token::<D>().kind,
      OreqlSyntaxKind::Plus | OreqlSyntaxKind::Minus | OreqlSyntaxKind::KeywordNot
    ) {
      self.eat_next_significant_token::<D>();
    }

    let kind = self.peek_next_significant_token::<D>().kind;
    match kind {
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
        if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::LParen {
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
      let next = self.peek_next_significant_token::<D>().kind;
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
