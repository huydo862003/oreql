use super::*;

#[test]
fn hive__call_procedure__unsupported__should_produce_error_node() {
  assert_tree!(
    HiveDialect,
    "CALL my_proc(1, 'a')",
    r#"(ErrorNode
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (Number "1")
  (Comma ",")
  (Whitespace " ")
  (String "'a'")
  (RParen ")"))"#
  );
}
