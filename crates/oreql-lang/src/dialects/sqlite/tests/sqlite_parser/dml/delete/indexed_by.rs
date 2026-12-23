use super::*;

/// DELETE with INDEXED BY hints the query planner to use a specific index
#[test]
fn sqlite__delete__indexed_by__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t INDEXED BY idx WHERE a = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (Whitespace " ")
  (KeywordIndexedBy "INDEXED BY")
  (Whitespace " ")
  (Identifier "idx")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
