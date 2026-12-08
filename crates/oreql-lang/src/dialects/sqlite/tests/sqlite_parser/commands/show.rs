use super::*;

/* unsupported */

/// SHOW TABLES is not supported in SQLite
#[test]
#[ignore]
fn show_tables() {
  assert_tree!(
    SqliteDialect,
    "SHOW TABLES",
    r#"(ErrorNode
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
