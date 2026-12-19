use super::*;

#[test]
fn base__create_index__with_multi_column__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (a, b, c)",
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
    (Identifier "a"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "c"))
  (RParen ")"))"#
  );
}
