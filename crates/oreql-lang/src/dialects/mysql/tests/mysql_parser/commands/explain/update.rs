use super::*;

#[test]
fn mysql__explain_update__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN UPDATE users SET a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (UpdateStatement
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "users")))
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
