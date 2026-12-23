use super::*;

/// EXPLAIN wrapping a DELETE statement
#[test]
fn sqlite__explain__delete__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN DELETE FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// EXPLAIN wrapping a DELETE with WHERE clause
#[test]
fn sqlite__explain__delete_where__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN DELETE FROM t WHERE id = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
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
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
