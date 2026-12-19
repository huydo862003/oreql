use super::*;

/// TRUNCATE TABLE is not supported in SQLite
#[test]
fn sqlite__truncate_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "TRUNCATE TABLE t",
    r#"(ErrorNode
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
