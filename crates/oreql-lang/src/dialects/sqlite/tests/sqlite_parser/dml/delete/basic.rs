use super::*;

/// DELETE FROM with WHERE clause
#[test]
fn delete_where() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t WHERE a = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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

/* delete all rows */

/// DELETE FROM without WHERE clause to delete all rows
#[test]
fn delete_all_rows() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
