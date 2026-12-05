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

    // Optional index name (may be omitted for anonymous indexes)
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordOn | OreqlSyntaxKind::KeywordUsing
    ) {
      D::parse_identifier(self);
    }

    // Post-name / pre-ON properties via dispatch table, e.g MySQL `USING method`
    D::parse_create_index_post_name(self);

    // ON keyword and target table reference
    self.expect::<D>(
      OreqlSyntaxKind::KeywordOn,
      OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
    );
    D::parse_table_reference(self);

    // Post-ON / pre-column-list properties via dispatch table, e.g PostgreSQL `USING method`
    D::parse_create_index_post_on(self);

    // Parenthesized column list wrapped in OrderedExpression items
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
        self.builder.start_node();
        D::parse_expression(self);
        // Optional COLLATE collation_name
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordCollate) {
          D::parse_identifier(self);
        }
        // Optional ASC/DESC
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
        // Recover unexpected tokens inside index column list to next , or )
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
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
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
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `INDEX`, e.g `CONCURRENTLY`, `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_index_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name / pre-`ON` properties for `CREATE INDEX`, e.g MySQL `USING method`
  #[inline]
  pub fn parse_create_index_post_name<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-`ON table` / pre-column-list properties for `CREATE INDEX`, e.g PostgreSQL `USING method`
  #[inline]
  pub fn parse_create_index_post_on<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-body properties after `(cols)`, e.g `WHERE`, `INCLUDE`, `USING`
  #[inline]
  pub fn parse_create_index_post_body<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(properties);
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
mod tests {
  use crate::assert_tree;
  use crate::base_dialect::DialectParser;
  use crate::base_dialect::context::ParserContext;
  use crate::tests::utils::TestBaseDialect;
  use crate::types::{AstNode, CreateIndexStatement, OreqlStringPool};

  #[test]
  fn create_index() {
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (ColumnReference
      (Identifier "col")))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_index_with_where() {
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (ColumnReference
      (Identifier "col")))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "active"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))))"#
    );
  }

  #[test]
  fn create_unique_index_multiple_cols() {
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (ColumnReference
      (Identifier "a"))
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (Comma ",")
  (OrderedExpression
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_unique_index() {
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (ColumnReference
      (Identifier "a")))
  (Comma ",")
  (OrderedExpression
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_index_typed_ast_fields() {
    let pool = OreqlStringPool::new(
      "CREATE INDEX IF NOT EXISTS idx ON t USING btree (a DESC, b) WHERE a > 0",
    );
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.is_empty());
    let tree = ctx.builder.finish();
    let statement = CreateIndexStatement::cast(tree.root()).unwrap();
    assert!(statement.if_not_exists().is_some());
    assert_eq!(statement.columns().count(), 2);
    assert!(statement.where_clause().is_some());
  }
}
