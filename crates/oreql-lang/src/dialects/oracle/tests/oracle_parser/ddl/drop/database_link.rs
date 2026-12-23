use super::*;

#[test]
fn oracle__drop_database_link__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP DATABASE LINK remote_db",
    r#"(DropDatabaseLinkStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "remote_db"))"#
  );
}

#[test]
fn oracle__drop_database_link__public__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP PUBLIC DATABASE LINK remote_db",
    r#"(DropDatabaseLinkStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordPublic "PUBLIC")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "remote_db"))"#
  );
}
