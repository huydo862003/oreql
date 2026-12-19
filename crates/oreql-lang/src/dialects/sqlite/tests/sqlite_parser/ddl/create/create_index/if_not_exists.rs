use super::*;

/// CREATE INDEX IF NOT EXISTS skips creation when the index already exists
#[test]
fn sqlite__create_index_statement__with_if_not_exists_guard__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX IF NOT EXISTS idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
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
