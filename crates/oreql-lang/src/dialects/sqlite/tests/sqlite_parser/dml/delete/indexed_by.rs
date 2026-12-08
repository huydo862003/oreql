use super::*;

/// DELETE with INDEXED BY hints the query planner to use a specific index
#[test]
#[ignore]
fn delete_indexed_by() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t INDEXED BY idx WHERE a = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (KeywordIndexedBy "INDEXED BY")
    (Whitespace " ")
    (Identifier "idx"))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
