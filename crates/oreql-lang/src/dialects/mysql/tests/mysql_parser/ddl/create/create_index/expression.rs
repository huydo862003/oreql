use super::*;

/// CREATE INDEX with expression column
#[test]
fn mysql__create_index__expression() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX idx ON t ((a + b))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (ParenExpression
      (LParen "(")
      (BinaryExpression
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")")))
  (RParen ")"))"#
  );
}
