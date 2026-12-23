use super::*;

/// UPDATE with RETURNING clause
#[test]
fn sqlite__update__returning__should_parse() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = 1 RETURNING a",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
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
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (Whitespace " ")
    (Identifier "a")))"#
  );
}
