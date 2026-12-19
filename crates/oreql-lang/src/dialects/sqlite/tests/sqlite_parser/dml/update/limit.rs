use super::*;

/// UPDATE with LIMIT restricts the number of rows updated
#[test]
fn sqlite__update_statement__with_limit_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = 1 LIMIT 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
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
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}
