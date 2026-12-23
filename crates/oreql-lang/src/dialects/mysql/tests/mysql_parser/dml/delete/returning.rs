use super::*;

/// DELETE with RETURNING clause
#[test]
fn mysql__delete__returning__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DELETE FROM t RETURNING *",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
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
