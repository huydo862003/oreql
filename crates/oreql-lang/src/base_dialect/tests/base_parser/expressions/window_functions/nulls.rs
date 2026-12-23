use super::*;

/// IGNORE NULLS postfix qualifier
#[test]
fn base__window_functions__ignore_nulls__should_parse() {
  assert_expression!(
    "LAST_VALUE(col) IGNORE NULLS OVER (ORDER BY id)",
    r#"(WindowCallExpression
  (UnaryExpression
    (CallExpression
      (Identifier "LAST_VALUE")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))
    (Operator
      (Whitespace " ")
      (KeywordIgnore "IGNORE")
      (Whitespace " ")
      (KeywordNulls "NULLS")))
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

/// RESPECT NULLS postfix qualifier
#[test]
fn base__window_functions__respect_nulls__should_parse() {
  assert_expression!(
    "FIRST_VALUE(col) RESPECT NULLS OVER (ORDER BY id)",
    r#"(WindowCallExpression
  (UnaryExpression
    (CallExpression
      (Identifier "FIRST_VALUE")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))
    (Operator
      (Whitespace " ")
      (KeywordRespect "RESPECT")
      (Whitespace " ")
      (KeywordNulls "NULLS")))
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
