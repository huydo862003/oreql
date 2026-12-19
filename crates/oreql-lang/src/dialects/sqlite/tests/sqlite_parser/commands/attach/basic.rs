use super::*;

/// ATTACH DATABASE with DATABASE keyword connects an external file
#[test]
fn sqlite__attach_statement__with_database_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ATTACH DATABASE 'test.db' AS test_db",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (StringLiteral
    (Whitespace " ")
    (String "'test.db'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "test_db"))"#
  );
}

/// ATTACH without DATABASE keyword also connects an external file
#[test]
fn sqlite__attach_statement__without_database_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ATTACH 'test.db' AS test_db",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (StringLiteral
    (Whitespace " ")
    (String "'test.db'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "test_db"))"#
  );
}
