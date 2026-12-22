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

#[test]
fn postgres__select__window_filter_expr__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT sum(a) FILTER (WHERE a > 0) OVER (ORDER BY a) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (FilterExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "sum")
            (LParen "(")
            (Identifier "a")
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
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "a")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn postgres__select__window_filter_count__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT count(*) FILTER (WHERE active) OVER (PARTITION BY dept) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (FilterExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "count")
            (LParen "(")
            (StarExpression
              (Star "*"))
            (RParen ")"))
          (Whitespace " ")
          (KeywordFilter "FILTER")
          (Whitespace " ")
          (LParen "(")
          (KeywordWhere "WHERE")
          (Whitespace " ")
          (Identifier "active")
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
      (Identifier "t"))))"#
  );
}
