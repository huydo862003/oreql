use super::*;

#[test]
fn tsql__approx_percentile_cont__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "APPROX_PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY val)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "APPROX_PERCENTILE_CONT")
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
      (Identifier "val")))
  (RParen ")"))"#
  );
}
