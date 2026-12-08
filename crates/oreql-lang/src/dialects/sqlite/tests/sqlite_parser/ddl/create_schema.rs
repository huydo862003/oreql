use super::*;

/* unsupported */

/// CREATE SCHEMA is not supported in SQLite
#[test]
#[ignore]
fn create_schema() {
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
