use super::*;

/* unsupported */

/// GRANT is not supported in SQLite
#[test]
#[ignore]
fn grant_select() {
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
#[ignore]
fn revoke_select() {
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
