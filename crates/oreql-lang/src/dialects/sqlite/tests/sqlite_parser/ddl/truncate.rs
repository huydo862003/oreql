use super::*;

/* unsupported */

/// TRUNCATE TABLE is not supported in SQLite
#[test]
#[ignore]
fn truncate_table() {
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
