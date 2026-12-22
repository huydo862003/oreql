use super::*;

#[test]
fn postgres__detach__with_database__should_produce_error_node() {
  assert_tree!(
    PostgresDialect,
    "DETACH DATABASE test",
    r#"(ErrorNode
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}

#[test]
fn postgres__detach__simple__should_produce_error_node() {
  assert_tree!(
    PostgresDialect,
    "DETACH test",
    r#"(ErrorNode
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}
