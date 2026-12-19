use super::*;

/// EXPLAIN wrapping a SELECT statement
#[test]
fn sqlite__explain_select() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// EXPLAIN wrapping a SELECT with FROM clause
#[test]
fn sqlite__explain_select_from() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (StarExpression
        (Whitespace " ")
        (Star "*")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))))))"#
  );
}

/// EXPLAIN wrapping a SELECT with WHERE clause
#[test]
fn sqlite__explain_select_where() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN SELECT a FROM t WHERE a > 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
