use super::*;

/// DETACH DATABASE is not supported in Oracle
#[test]
fn oracle__detach__when_used__should_produce_error_node() {
  assert_tree!(
    OracleDialect,
    "DETACH DATABASE test",
    r#"(ErrorNode
  (Identifier "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}
