use super::*;

/// EXPLAIN wrapping an UPDATE statement
#[test]
fn sqlite__explain_update() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN UPDATE t SET a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (UpdateStatement
    (Whitespace " ")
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
          (Number "1"))))))"#
  );
}
