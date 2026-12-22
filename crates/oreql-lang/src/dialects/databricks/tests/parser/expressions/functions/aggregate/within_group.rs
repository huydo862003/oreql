use super::*;

/// Databricks PERCENTILE_CONT with WITHIN GROUP ordered set aggregate
#[test]
fn databricks__percentile_cont__within_group__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY col)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "PERCENTILE_CONT")
    (LParen "(")
    (NumberLiteral
      (Number "0.5"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")))
  (RParen ")"))"#
  );
}

/// Databricks LISTAGG with WITHIN GROUP ordered set aggregate
#[test]
fn databricks__listagg__within_group__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "LISTAGG(col, ',') WITHIN GROUP (ORDER BY col)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "LISTAGG")
    (LParen "(")
    (Identifier "col")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "','"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")))
  (RParen ")"))"#
  );
}
