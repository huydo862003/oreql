use super::*;

/// UPDATE with function calls in SET
#[test]
fn postgres__update__functions_in_set__should_parse() {
  assert_tree!(
    PostgresDialect,
    "UPDATE t SET a = NOW(), b = COALESCE(c, 0)",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "NOW")
        (LParen "(")
        (RParen ")")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (Identifier "COALESCE")
        (LParen "(")
        (Identifier "c")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
        (RParen ")")))))"#
  );
}
