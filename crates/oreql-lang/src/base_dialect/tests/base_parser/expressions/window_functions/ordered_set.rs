use super::*;

/// WITHIN GROUP ordered set aggregate
#[test]
fn base__window_functions__within_group__should_parse() {
  assert_expression!(
    "percentile_cont(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "percentile_cont")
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
      (Identifier "salary")))
  (RParen ")"))"#
  );
}
