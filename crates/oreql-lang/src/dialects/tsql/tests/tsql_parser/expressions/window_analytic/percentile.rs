use super::*;

#[test]
fn tsql__expressions__percentile_cont__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY val) OVER (PARTITION BY grp)",
    r#"(WindowCallExpression
  (WithinGroupExpression
    (CallExpression
      (Identifier "PERCENTILE_CONT")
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
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "grp"))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__expressions__percentile_disc__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY val) OVER (PARTITION BY grp)",
    r#"(WindowCallExpression
  (WithinGroupExpression
    (CallExpression
      (Identifier "PERCENTILE_DISC")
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
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "grp"))
    (RParen ")")))"#
  );
}
