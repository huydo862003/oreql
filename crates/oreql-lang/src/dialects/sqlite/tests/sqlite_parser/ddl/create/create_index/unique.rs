use super::*;

/// CREATE UNIQUE INDEX enforces uniqueness on the indexed column
#[test]
fn sqlite__create_index_statement__with_unique_modifier__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE UNIQUE INDEX idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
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
  (RParen ")"))"#
  );
}
