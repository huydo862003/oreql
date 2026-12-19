use super::*;

/// DELETE with INDEXED BY hints the query planner to use a specific index
#[test]
fn sqlite__delete_indexed_by() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t INDEXED BY idx WHERE a = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (ErrorNode
    (Whitespace " ")
    (KeywordIndexedBy "INDEXED BY")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "a")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Number "1")))"#
  );
}
