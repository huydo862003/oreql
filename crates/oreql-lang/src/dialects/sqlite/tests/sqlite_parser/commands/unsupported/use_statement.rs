use super::*;

/// USE statement is not supported in SQLite
#[test]
fn sqlite__use_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "USE mydb",
    r#"(ErrorNode
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
