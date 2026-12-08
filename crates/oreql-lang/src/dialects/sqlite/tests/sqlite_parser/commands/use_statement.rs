use super::*;

/* unsupported */

/// USE statement is not supported in SQLite
#[test]
#[ignore]
fn use_statement() {
  assert_tree!(
    SqliteDialect,
    "USE mydb",
    r#"(ErrorNode
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
