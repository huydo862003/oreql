use super::*;

/// DETACH DATABASE is not supported in TSQL
#[test]
fn tsql__detach__when_used__should_produce_error_node() {
  assert_tree!(
    TsqlDialect,
    "DETACH DATABASE test",
    r#"(ErrorNode
  (Identifier "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}
