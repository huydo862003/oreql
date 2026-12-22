use super::*;

#[test]
fn redshift__listagg_within_group__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LISTAGG(name, ',') WITHIN GROUP (ORDER BY id)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "LISTAGG")
    (LParen "(")
    (Identifier "name")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "','"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__listagg_distinct__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LISTAGG(DISTINCT col, ',')",
    r#"(CallExpression
  (Identifier "LISTAGG")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__approximate_percentile_disc__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "APPROXIMATE PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(UnaryExpression
  (KeywordApproximate "APPROXIMATE")
  (WithinGroupExpression
    (CallExpression
      (Whitespace " ")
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
        (Identifier "salary")))
    (RParen ")")))"#
  );
}

#[test]
fn redshift__median_window__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "MEDIAN(salary) OVER (PARTITION BY dept)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "MEDIAN")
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
    (RParen ")")))"#
  );
}
