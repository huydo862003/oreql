use super::*;

/// DESCRIBE statement is not supported in SQLite
#[test]
fn sqlite__describe_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "DESCRIBE t",
    r#"(ErrorNode
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
