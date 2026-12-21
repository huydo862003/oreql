use super::*;

/// EXPLAIN with a simple SELECT literal
#[test]
fn postgres__explain__select_literal__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// EXPLAIN with a SELECT that has a WHERE clause
#[test]
fn postgres__explain__select_with_where__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN SELECT a FROM t WHERE b = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "b")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
