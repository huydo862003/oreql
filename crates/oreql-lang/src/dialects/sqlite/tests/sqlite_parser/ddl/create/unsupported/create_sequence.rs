use super::*;

/// CREATE SEQUENCE is not supported in SQLite
#[test]
fn sqlite__create_sequence_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "CREATE SEQUENCE my_seq",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "my_seq"))"#
  );
}
