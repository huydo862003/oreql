use super::*;

/// DROP INDEX basic
#[test]
fn postgres__drop_index__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

/// DROP INDEX CONCURRENTLY
#[test]
fn postgres__drop_index__concurrently__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP INDEX CONCURRENTLY idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}
