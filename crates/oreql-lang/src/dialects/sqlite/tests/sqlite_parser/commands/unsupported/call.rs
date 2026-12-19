use super::*;

/// CALL statement is not supported in SQLite
#[test]
fn sqlite__call_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "CALL myproc()",
    r#"(ErrorNode
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "myproc")
  (LParen "(")
  (RParen ")"))"#
  );
}
