use super::*;

/// NTH_VALUE window function - ISO SQL T618
#[test]
fn base__function_calls__nth_value_window__should_parse() {
  assert_expression!(
    "NTH_VALUE(salary, 2) OVER (ORDER BY id)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "NTH_VALUE")
    (LParen "(")
    (Identifier "salary")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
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
