use super::*;

/// DECLARE statement is not supported in SQLite
#[test]
fn sqlite__declare_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "DECLARE @x INT",
    r#"(ErrorNode
  (Whitespace " ")
  (At "@")
  (Identifier "x")
  (Whitespace " ")
  (KeywordInt "INT"))"#
  );
}
