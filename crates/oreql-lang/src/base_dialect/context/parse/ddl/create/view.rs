//! Backbone parsing methods for `CREATE VIEW`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] VIEW [2] name [(cols)] AS query [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`, `TEMP`, `MATERIALIZED`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-body properties, e.g `WITH CHECK OPTION`
  #[inline]
  pub fn parse_create_view<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    // Consume `CREATE` and parse prefix modifiers
    self.eat_next_significant_token::<D>();
    D::parse_create_view_prefix_modifier(self);

    // Expect `VIEW` and parse postfix modifiers
    self.expect::<D>(
      OreqlSyntaxKind::KeywordView,
      OreqlDiagnosticKind::ExpectedToken { expected: "VIEW" },
    );
    D::parse_create_view_postfix_modifier(self);

    // Parse view name and optional column list `(col1, col2, ...)`
    D::parse_name_reference(self);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.eat_next_significant_token::<D>(); // (
      loop {
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
          || self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
        {
          break;
        }
        D::parse_identifier(self);
        // Recover unexpected tokens inside column list to next , or )
        if !matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::Comma
            | OreqlSyntaxKind::RParen
            | OreqlSyntaxKind::Semicolon
            | OreqlSyntaxKind::CustomStatementDelimiter
            | OreqlSyntaxKind::Eof
        ) {
          self.synchronize_view_column_item::<D>();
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

    // Parse post-name / pre-AS properties via dispatch table
    D::parse_create_view_post_name(self);

    // Recover any redundant tokens before AS (only when AS is actually present ahead)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs) {
      let end_tokens = &D::parser_config().statement_end_tokens;
      let mut index = 0usize;
      let has_as = loop {
        let kind = self.peek_nth_significant_token::<D>(index).kind;
        if kind == OreqlSyntaxKind::KeywordAs {
          break true;
        }
        if end_tokens.contains(kind) {
          break false;
        }
        index += 1;
      };
      if has_as {
        self.synchronize_until::<D>(
          OreqlDiagnosticKind::UnexpectedToken,
          |kind| kind == OreqlSyntaxKind::KeywordAs,
        );
      }
    }

    // Expect `AS`, parse query body, and parse post-body properties
    self.expect::<D>(
      OreqlSyntaxKind::KeywordAs,
      OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
    );
    D::parse_dml_query_statement(self);
    D::parse_create_view_post_body(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateViewStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `VIEW`, e.g `OR REPLACE`, `TEMP`
  #[inline]
  pub fn parse_create_view_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `VIEW`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_view_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name / pre-`AS` properties for `CREATE VIEW`, e.g `WITH (...)`, `OPTIONS (...)`, `COMMENT '...'`
  #[inline]
  pub fn parse_create_view_post_name<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse post-body properties after the query, e.g `WITH CHECK OPTION`
  #[inline]
  pub fn parse_create_view_post_body<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// Synchronize past unexpected tokens inside `CREATE VIEW (...)` column list until `,` or `)`
  #[inline]
  fn synchronize_view_column_item<D: DialectParser>(&mut self) {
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
  use crate::base_dialect::DialectParser;
  use crate::base_dialect::context::ParserContext;
  use crate::tests::utils::TestBaseDialect;
  use crate::{OreqlDiagnosticKind, OreqlStringPool, assert_tree};

  #[test]
  fn create_view__should_parse() {
    assert_tree!(
      "CREATE VIEW v AS SELECT * FROM t",
      r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
    );
  }

  #[test]
  fn create_or_replace_view__should_parse() {
    assert_tree!(
      "CREATE OR REPLACE VIEW v AS SELECT 1",
      r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
    );
  }

  #[test]
  fn create_temp_view_if_not_exists__should_parse() {
    assert_tree!(
      "CREATE TEMPORARY VIEW IF NOT EXISTS v (a, b) AS SELECT 1, 2",
      r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
    );
  }

  #[test]
  fn create_view_columns__should_parse() {
    assert_tree!(
      "CREATE VIEW v (a, b) AS SELECT 1, 2",
      r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
    );
  }

  #[test]
  fn create_view_missing_as__should_emit_diagnostic() {
    let pool = OreqlStringPool::new("CREATE VIEW v SELECT 1");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedToken { expected: "AS" }]
    );
  }

  #[test]
  fn create_view_with_post_name_options__should_parse() {
    assert_tree!(
      "CREATE VIEW v (a) WITH (security_barrier = true) AS SELECT 1",
      r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (RParen ")")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (Identifier "security_barrier")
  (Whitespace " ")
  (Eq "=")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "true"))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
    );
  }
}
