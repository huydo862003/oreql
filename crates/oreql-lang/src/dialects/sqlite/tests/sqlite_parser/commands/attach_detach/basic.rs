use super::*;

#[test]
fn sqlite__attach_database__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ATTACH DATABASE 'aux.db' AS aux",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (StringLiteral
    (Whitespace " ")
    (String "'aux.db'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "aux"))"#
  );
}

#[test]
fn sqlite__detach_database__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DETACH DATABASE aux",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "aux"))"#
  );
}
