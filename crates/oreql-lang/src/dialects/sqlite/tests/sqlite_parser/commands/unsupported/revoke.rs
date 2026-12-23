use super::*;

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
