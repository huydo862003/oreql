use super::*;

/* unsupported */

/// DECLARE statement produces ErrorNode because SQLite does not support it
#[test]
fn declare_variable() {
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
