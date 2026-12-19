use super::*;

/// GRANT is not supported in SQLite
#[test]
fn sqlite__grant_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "GRANT SELECT ON t TO user1",
    r#"(ErrorNode
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "user1"))"#
  );
}

/// REVOKE is not supported in SQLite
#[test]
fn sqlite__revoke_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "REVOKE SELECT ON t FROM user1",
    r#"(ErrorNode
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "user1"))"#
  );
}
