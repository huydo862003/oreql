use super::*;

#[test]
fn tsql__expressions__cume_dist__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CUME_DIST() OVER (ORDER BY score)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "CUME_DIST")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "score")))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__expressions__percent_rank__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PERCENT_RANK() OVER (ORDER BY score)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "PERCENT_RANK")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "score")))
    (RParen ")")))"#
  );
}
