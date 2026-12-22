use super::*;

/// ROW_NUMBER window function with PARTITION BY and ORDER BY
#[test]
fn oracle__functions__window__row_number__should_parse() {
  assert_expression!(
    OracleDialect,
    "ROW_NUMBER() OVER (PARTITION BY dept ORDER BY sal)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "ROW_NUMBER")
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
        (Identifier "sal")))
    (RParen ")")))"#
  );
}
