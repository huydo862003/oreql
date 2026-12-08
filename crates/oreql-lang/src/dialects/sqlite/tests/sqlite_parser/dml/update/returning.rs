use super::*;

/// UPDATE with RETURNING clause
#[test]
fn update_returning() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = 1 RETURNING a",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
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
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))))"#
  );
}
