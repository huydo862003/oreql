use super::*;

/* unsupported */

/// DESCRIBE statement is not supported in SQLite
#[test]
#[ignore]
fn describe_table() {
  assert_tree!(
    SqliteDialect,
    "DESCRIBE t",
    r#"(ErrorNode
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
