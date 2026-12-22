use super::*;

/// Window function with PARTITION BY and ORDER BY
#[test]
fn base__window_functions__window_function_partition_order__should_parse() {
  assert_expression!(
    "row_number() OVER (PARTITION BY dept ORDER BY salary DESC)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "row_number")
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

/// Window function with FILTER clause
#[test]
fn base__window_functions__window_function_with_filter__should_parse() {
  assert_expression!(
    "COUNT(*) FILTER (WHERE a > 0) OVER (PARTITION BY b)",
    r#"(WindowCallExpression
  (FilterExpression
    (CallExpression
      (Identifier "COUNT")
      (LParen "(")
      (StarExpression
        (Star "*"))
      (RParen ")"))
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (LParen "(")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")")))"#
  );
}

/// Window function with named window reference
#[test]
fn base__window_functions__window_function_named_ref__should_parse() {
  assert_expression!(
    "ROW_NUMBER() OVER w",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "ROW_NUMBER")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (Whitespace " ")
  (Identifier "w"))"#
  );
}
