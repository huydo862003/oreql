use super::*;

/// DELETE with RETURNING clause
#[test]
fn delete_returning() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t RETURNING *",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (StarExpression
      (Whitespace " ")
      (Star "*"))))"#
  );
}
