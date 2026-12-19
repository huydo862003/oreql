use super::*;

/// CREATE INDEX with a schema-qualified table reference
#[test]
fn sqlite__create_index_statement__with_schema_qualified_table__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON main.t (a)",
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
    (Identifier "main")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}
