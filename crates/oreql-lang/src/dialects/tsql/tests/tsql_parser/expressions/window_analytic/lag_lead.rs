use super::*;

#[test]
fn tsql__expressions__lag_over__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LAG(val, 1, 0) OVER (ORDER BY id)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LAG")
    (LParen "(")
    (Identifier "val")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))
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
        (Identifier "id")))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__expressions__lead_over__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LEAD(val, 1, 0) OVER (ORDER BY id)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LEAD")
    (LParen "(")
    (Identifier "val")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))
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
        (Identifier "id")))
    (RParen ")")))"#
  );
}
