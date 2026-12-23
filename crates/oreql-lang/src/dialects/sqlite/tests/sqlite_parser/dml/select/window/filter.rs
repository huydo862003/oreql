use super::*;

/// Window function with FILTER clause
#[test]
fn sqlite__select__window_function_filter__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT COUNT(*) FILTER (WHERE a > 0) OVER () FROM t",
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
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Window function with FILTER clause and OVER with PARTITION BY
#[test]
fn sqlite__select__window_filter_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT COUNT(*) FILTER (WHERE a > 0) OVER (PARTITION BY b) FROM t",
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
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
