use super::*;

/// DETACH DATABASE is not supported in MySQL
#[test]
fn mysql__detach__when_used__should_produce_error_node() {
  assert_tree!(
    MysqlDialect,
    "DETACH DATABASE test",
    r#"(ErrorNode
  (Identifier "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}
