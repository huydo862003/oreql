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
