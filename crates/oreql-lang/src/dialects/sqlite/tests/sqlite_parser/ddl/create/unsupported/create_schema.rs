use super::*;

/// CREATE SCHEMA is not supported in SQLite
#[test]
fn sqlite__create_schema_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "CREATE SCHEMA my_schema",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "my_schema"))"#
  );
}
