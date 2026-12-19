use super::*;

/// UPDATE with function calls in SET
#[test]
fn sqlite__update__functions_in_set__should_parse() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = TYPEOF(b), c = REPLACE(d, 'x', 'y')",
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
        (Identifier "TYPEOF")
        (LParen "(")
        (Identifier "b")
        (RParen ")")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "c")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (LParen "(")
        (Identifier "d")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'x'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'y'"))
        (RParen ")")))))"#
  );
}
