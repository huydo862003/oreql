use super::*;

/// UPDATE with INDEXED BY hints the query planner to use a specific index
#[test]
#[ignore]
fn update_indexed_by() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t INDEXED BY idx SET a = 1 WHERE a > 0",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordIndexedBy "INDEXED BY")
  (Whitespace " ")
  (Identifier "idx")
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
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
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}
