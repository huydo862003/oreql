use super::*;

/// DELETE with LIMIT restricts the number of rows deleted
#[test]
fn sqlite__delete_statement__with_limit_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DELETE FROM t LIMIT 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}
