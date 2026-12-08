use super::*;

use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, WithClauseConfig,
};
use crate::tests::utils::render_sexpr;
use crate::types::OreqlStringPool;

/// WITH/CTE clause: basic CTE followed by SELECT
#[test]
fn select_with_cte() {
  assert_tree!(
    "WITH cte AS (SELECT 1) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

/// WITH/CTE clause: CTE with explicit column list
#[test]
fn select_with_cte_columns() {
  assert_tree!(
    "WITH cte (a, b) AS (SELECT 1, 2) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (ColumnReference
        (Identifier "a"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

/// CTE with optional AS: dialect that sets cte_as_required = false allows omitting AS
#[test]
fn select_cte_as_optional() {
  struct OptionalAsDialect;

  impl DialectParser for OptionalAsDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<OptionalAsDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectParserConfig<OptionalAsDialect>> =
        std::sync::LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
    fn parse_with_clause(context: &mut ParserContext<'_>) {
      let mut config = WithClauseConfig::from_dialect::<Self>();
      config.cte_as_required = false;
      context.parse_with_clause::<Self>(&config);
    }
  }

  let sql = "WITH cte (SELECT 1) SELECT * FROM cte";
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  OptionalAsDialect::parse_statement(&mut ctx);
  assert!(
    ctx.diagnostics.is_empty(),
    "unexpected diagnostics: {:?}",
    ctx.diagnostics
  );
  let tree = ctx.builder.finish();
  let output = render_sexpr(tree.root(), &pool, 0);
  let expected = r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "cte"))))"#;
  assert_eq!(output, expected, "\ninput: {sql:?}");
}
