//! Backbone parsing methods for `EXPLAIN`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `EXPLAIN [1] statement`
  ///
  /// - [1] options, e.g `ANALYZE`, `FORMAT JSON`, `(ANALYZE, BUFFERS, FORMAT JSON)`
  #[inline]
  pub fn parse_explain<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExplain));
    self.eat_next_significant_token::<D>(); // EXPLAIN

    // [1] options via dispatch table
    D::parse_explain_prefix_modifier(self);

    // Inner statement
    D::parse_statement(self);

    self.builder.finish_node(OreqlSyntaxKind::ExplainStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse EXPLAIN options using dispatch table, e.g `ANALYZE`, `FORMAT JSON`
  #[inline]
  pub fn parse_explain_prefix_modifier<D: DialectParser>(&mut self, options: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(options);
  }

  /// [Dispatch handler] `FORMAT identifier`
  #[inline]
  pub(crate) fn parse_explain_format<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFormat));
    self.eat_next_significant_token::<D>(); // FORMAT
    D::parse_identifier(self);
  }

  /// [Dispatch handler] PostgreSQL parenthesized options: `(ANALYZE, BUFFERS, FORMAT JSON)`
  #[inline]
  pub(crate) fn parse_explain_parenthesized_options<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen));
    self.eat_next_significant_token::<D>(); // (
    while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
      && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
    {
      // Option name (may be a keyword like ANALYZE or FORMAT, or an identifier like BUFFERS)
      self.eat_next_significant_token::<D>();
      // Optional value before `,` or `)` (e.g `FORMAT JSON`, `ANALYZE true`)
      if !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
      ) {
        self.eat_next_significant_token::<D>();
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
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn explain_select__should_parse() {
    assert_tree!(
      "EXPLAIN SELECT 1",
      r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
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
  fn explain_format_json__should_parse() {
    assert_tree!(
      "EXPLAIN FORMAT JSON SELECT 1",
      r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON")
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
  fn explain_analyze__should_parse() {
    assert_tree!(
      "EXPLAIN ANALYZE SELECT * FROM t",
      r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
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
  fn explain_parenthesized_options__should_parse() {
    assert_tree!(
      "EXPLAIN (ANALYZE, BUFFERS, FORMAT JSON) SELECT 1",
      r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (LParen "(")
  (KeywordAnalyze "ANALYZE")
  (Comma ",")
  (Whitespace " ")
  (Identifier "BUFFERS")
  (Comma ",")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON")
  (RParen ")")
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
