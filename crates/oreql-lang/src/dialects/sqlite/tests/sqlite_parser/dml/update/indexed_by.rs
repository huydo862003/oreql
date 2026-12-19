use super::*;

/// UPDATE with INDEXED BY hints the query planner to use a specific index
#[test]
fn sqlite__update_indexed_by() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t INDEXED BY idx SET a = 1 WHERE a > 0",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (ErrorNode
    (Whitespace " ")
    (KeywordIndexedBy "INDEXED BY")
    (Whitespace " ")
    (Identifier "idx"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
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
        (Number "0")))))"#
  );
}
