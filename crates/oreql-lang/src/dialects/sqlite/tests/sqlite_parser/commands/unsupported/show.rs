use super::*;

/// SHOW TABLES is not supported in SQLite
#[test]
fn sqlite__show_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "SHOW TABLES",
    r#"(ErrorNode
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
