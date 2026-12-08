use super::*;

/// ATTACH DATABASE connects an external database file
#[test]
fn attach_database() {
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

/// ATTACH without DATABASE keyword connects an external database file
#[test]
fn attach_without_database_keyword() {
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
