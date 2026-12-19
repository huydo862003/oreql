use super::*;

/// CREATE INDEX with an expression column
#[test]
fn postgres__create_index__expression_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (lower(name))",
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
    (CallExpression
      (Identifier "lower")
      (LParen "(")
      (Identifier "name")
      (RParen ")")))
  (RParen ")"))"#
  );
}
