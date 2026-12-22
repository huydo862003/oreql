use super::*;

#[test]
fn redshift__hll__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL(col)",
    r#"(CallExpression
  (Identifier "HLL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__aggregate_over_empty_window__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUM(a) OVER ()",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "SUM")
    (LParen "(")
    (Identifier "a")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__array_agg_order_by__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY_AGG(a ORDER BY b)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "a")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "b")))
  (RParen ")"))"#
  );
}
