use super::*;

/// ATTACH DATABASE is not supported in TSQL
#[test]
fn tsql__attach__when_used__should_produce_error_node() {
  assert_tree!(
    TsqlDialect,
    "ATTACH DATABASE 'test.db' AS test",
    r#"(ErrorNode
  (Identifier "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (String "'test.db'")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "test"))"#
  );
}
