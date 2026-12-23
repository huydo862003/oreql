use super::*;

/// NTILE window function - ISO SQL T614 ordered set
#[test]
fn base__window_functions__ntile__should_parse() {
  assert_expression!(
    "NTILE(4) OVER (ORDER BY salary)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "NTILE")
    (LParen "(")
    (NumberLiteral
      (Number "4"))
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
        (Identifier "salary")))
    (RParen ")")))"#
  );
}

/// PERCENT_RANK window function - ISO SQL T611 ordered set aggregate
#[test]
fn base__window_functions__percent_rank__should_parse() {
  assert_expression!(
    "PERCENT_RANK() OVER (PARTITION BY dept ORDER BY salary)",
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
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "salary")))
    (RParen ")")))"#
  );
}

/// CUME_DIST window function - ISO SQL T611 cumulative distribution
#[test]
fn base__window_functions__cume_dist__should_parse() {
  assert_expression!(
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

/// DENSE_RANK window function - ISO SQL T611 ranking with no gaps
#[test]
fn base__window_functions__dense_rank__should_parse() {
  assert_expression!(
    "DENSE_RANK() OVER (ORDER BY score DESC)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "DENSE_RANK")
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
        (Identifier "score")
        (OrderByQualifier
          (Whitespace " ")
          (KeywordDesc "DESC"))))
    (RParen ")")))"#
  );
}

/// RANK window function - ISO SQL T611 ranking with gaps for ties
#[test]
fn base__window_functions__rank__should_parse() {
  assert_expression!(
    "RANK() OVER (PARTITION BY dept ORDER BY salary DESC)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "RANK")
    (LParen "(")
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
        (Identifier "salary")
        (OrderByQualifier
          (Whitespace " ")
          (KeywordDesc "DESC"))))
    (RParen ")")))"#
  );
}
