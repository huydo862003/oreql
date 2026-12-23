use super::*;

/// DETACH DATABASE is not supported in Postgres
#[test]
fn postgres__detach__when_used__should_produce_error_node() {
  assert_tree!(
    PostgresDialect,
    "DETACH DATABASE test",
    r#"(ErrorNode
  (Identifier "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}
