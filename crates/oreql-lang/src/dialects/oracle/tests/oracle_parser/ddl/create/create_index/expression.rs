use super::*;

#[test]
fn oracle__create_index__expression__should_parse() {
  assert_tree!(
    OracleDialect,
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
