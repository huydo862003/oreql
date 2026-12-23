use super::*;

/// LEAD window function with offset - ISO SQL T615
#[test]
fn base__window_functions__lead__should_parse() {
  assert_expression!(
    "LEAD(salary, 1) OVER (ORDER BY id)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LEAD")
    (LParen "(")
    (Identifier "salary")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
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

/// LAG window function - ISO SQL T615
#[test]
fn base__window_functions__lag__should_parse() {
  assert_expression!(
    "LAG(salary) OVER (PARTITION BY dept ORDER BY id)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LAG")
    (LParen "(")
    (Identifier "salary")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "id")))
    (RParen ")")))"#
  );
}
