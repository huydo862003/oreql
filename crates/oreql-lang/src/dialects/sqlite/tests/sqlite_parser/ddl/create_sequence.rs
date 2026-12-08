use super::*;

/* unsupported */

/// CREATE SEQUENCE is not supported in SQLite
#[test]
#[ignore]
fn create_sequence() {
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
