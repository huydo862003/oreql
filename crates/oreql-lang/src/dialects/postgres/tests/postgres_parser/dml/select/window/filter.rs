use super::*;

/// Window function with FILTER clause
#[test]
fn postgres__select__window_function_filter__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT COUNT(*) FILTER (WHERE salary > 50000) OVER (PARTITION BY dept) FROM employees",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (FilterExpression
          (CallExpression
            (Whitespace " ")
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
            (Identifier "salary")
            (Operator
              (Whitespace " ")
              (Gt ">"))
            (NumberLiteral
              (Whitespace " ")
              (Number "50000")))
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
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees"))))"#
  );
}
