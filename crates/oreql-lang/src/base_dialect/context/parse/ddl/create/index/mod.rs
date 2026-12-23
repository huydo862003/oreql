//! Backbone parsing methods for `CREATE INDEX`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

mod handlers;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] INDEX [2] [name] ON table [USING method] (cols) [3]`
  ///
  /// - [1] prefix modifiers, e.g `UNIQUE`, `FULLTEXT`, `SPATIAL`
  /// - [2] postfix modifiers, e.g `CONCURRENTLY`, `IF NOT EXISTS`
  /// - [3] post-body properties, e.g `WHERE`, `INCLUDE`, `USING`
  #[inline]
  pub fn parse_create_index<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    // CREATE
    self.eat_next_significant_token::<D>();

    // [1] prefix modifiers
    D::parse_create_index_prefix_modifier(self);

    // INDEX
    self.expect::<D>(
      OreqlSyntaxKind::KeywordIndex,
      OreqlDiagnosticKind::ExpectedToken { expected: "INDEX" },
    );

    // [2] postfix modifiers
    D::parse_create_index_postfix_modifier(self);

    // Optional index name (may be omitted for anonymous indexes, may be schema-qualified)
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordOn | OreqlSyntaxKind::KeywordUsing
    ) {
      D::parse_name_reference(self);
    }

    // Post-name / pre-ON properties via dispatch table, e.g MySQL `USING method`
    D::parse_create_index_post_name(self);

    // Recover any redundant tokens before ON
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn)
      && !D::parser_config()
        .statement_end_tokens
        .contains(self.next_significant_kind::<D>())
    {
      self.synchronize_until::<D>(
        OreqlDiagnosticKind::UnexpectedToken,
        |kind| kind == OreqlSyntaxKind::KeywordOn,
      );
    }

    // ON keyword and target table reference
    self.expect::<D>(
      OreqlSyntaxKind::KeywordOn,
      OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
    );
    self.parse_dispatch::<D>(&D::parser_config().create_index_post_on_modifiers);
    D::parse_name_reference(self);

    // Post-ON / pre-column-list properties via dispatch table, e.g PostgreSQL `USING method`
    D::parse_create_index_post_on(self);

    // Parse parenthesized column list wrapped in OrderedExpression items
    if self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      loop {
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
          || self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
        {
          break;
        }

        // Start an ordered expression for this index column
        self.builder.start_node();

        // Column expression (may be a simple identifier or a complex expression)
        D::parse_expression(self);

        // Optional COLLATE collation_name
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordCollate) {
          D::parse_identifier(self);
        }

        // Dialect-specific post-column modifier (e.g PostgreSQL operator class)
        D::parse_create_index_post_column(self);

        // Optional ASC/DESC ordering
        if !self.eat_if::<D>(OreqlSyntaxKind::KeywordAsc) {
          self.eat_if::<D>(OreqlSyntaxKind::KeywordDesc);
        }

        // Optional NULLS FIRST/LAST
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordNulls) {
          if matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::KeywordFirst | OreqlSyntaxKind::KeywordLast
          ) {
            self.eat_next_significant_token::<D>();
          } else {
            let range = self.peek_next_significant_token::<D>().string;
            self.emit_error(
              OreqlDiagnosticKind::ExpectedOneOf {
                expected: "FIRST or LAST",
              },
              range.start_byte_offset,
              range.end_byte_offset,
            );
          }
        }
        self.builder.finish_node(OreqlSyntaxKind::OrderedExpression);

        // Recover unexpected tokens inside index column list to next comma or paren
        if !matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::Comma
            | OreqlSyntaxKind::RParen
            | OreqlSyntaxKind::Semicolon
            | OreqlSyntaxKind::CustomStatementDelimiter
            | OreqlSyntaxKind::Eof
        ) {
          self.synchronize_index_column_item::<D>();
        }
        // Advance past comma separator or break
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }

      // Expect closing paren
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }

    // [3] post-body properties
    D::parse_create_index_post_body(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateIndexStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `INDEX`, e.g `UNIQUE`, `FULLTEXT`
  #[inline]
  pub fn parse_create_index_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Dispatch handler] Wrap `token_count` index type modifier tokens in [`OreqlSyntaxKind::IndexTypeModifier`]
  #[inline]
  pub fn parse_index_type_modifier<D: DialectParser>(&mut self, token_count: usize) {
    self.builder.start_node();
    for _ in 0..token_count {
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::IndexTypeModifier);
  }

  /// [Backbone] Parse postfix modifiers after `INDEX`, e.g `CONCURRENTLY`, `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_index_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name / pre-`ON` properties for `CREATE INDEX`, e.g MySQL `USING method`
  #[inline]
  pub fn parse_create_index_post_name<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-`ON table` / pre-column-list properties for `CREATE INDEX`, e.g PostgreSQL `USING method`
  #[inline]
  pub fn parse_create_index_post_on<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-body properties after `(cols)`, e.g `WHERE`, `INCLUDE`, `USING`
  #[inline]
  pub fn parse_create_index_post_body<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// Synchronize past unexpected tokens inside `CREATE INDEX (...)` column list until `,` or `)`
  #[inline]
  fn synchronize_index_column_item<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| {
        matches!(
          kind,
          OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen
        )
      },
    );
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn create_index__should_parse() {
    assert_tree!(
      "CREATE INDEX idx ON t (col)",
      r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_index_with_where__should_parse() {
    assert_tree!(
      "CREATE INDEX idx ON t (col) WHERE active = true",
      r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))))"#
    );
  }

  #[test]
  fn create_unique_index_multiple_cols__should_parse() {
    assert_tree!(
      "CREATE UNIQUE INDEX idx ON t (a ASC, b DESC)",
      r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a")
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_unique_index__should_parse() {
    assert_tree!(
      "CREATE UNIQUE INDEX idx ON t (a, b DESC)",
      r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
    );
  }
}
