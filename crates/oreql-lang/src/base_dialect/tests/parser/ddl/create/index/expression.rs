use super::*;

#[test]
fn base__create_index__with_expression_column__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (lower(name))",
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
      (Identifier "name")
      (RParen ")")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__expression_lower__should_parse() {
  assert_tree!(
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
fn base__create_index__expression_concat__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (CONCAT(first_name, last_name))",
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
      (Identifier "CONCAT")
      (LParen "(")
      (Identifier "first_name")
      (Comma ",")
      (Whitespace " ")
      (Identifier "last_name")
      (RParen ")")))
  (RParen ")"))"#
  );
}
