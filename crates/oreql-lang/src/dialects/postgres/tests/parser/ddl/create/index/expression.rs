use super::*;

#[test]
fn postgres__create_index__expression_lower__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (lower(email))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (CallExpression
      (Identifier "lower")
      (LParen "(")
      (Identifier "email")
      (RParen ")")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__expression_concat__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t ((a || b))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (ParenExpression
      (LParen "(")
      (BinaryExpression
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (DPipe "||"))
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")")))
  (RParen ")"))"#
  );
}
/// Postgres CREATE INDEX with operator class
#[test]
fn postgres__create_index__operator_class__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (col text_pattern_ops)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col")
    (Whitespace " ")
    (Identifier "text_pattern_ops"))
  (RParen ")"))"#
  );
}
