use super::*;

#[test]
fn tsql__expressions__rank__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RANK() OVER (ORDER BY sal DESC)",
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
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "sal")
        (OrderByQualifier
          (Whitespace " ")
          (KeywordDesc "DESC"))))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__expressions__ntile__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NTILE(4) OVER (PARTITION BY dept ORDER BY sal)",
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
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "sal")))
    (RParen ")")))"#
  );
}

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
