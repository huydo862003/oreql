use super::*;

#[test]
fn oracle__create_database_link__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE DATABASE LINK remote_db CONNECT TO app_user IDENTIFIED BY secret USING 'tns_alias'",
    r#"(CreateDatabaseLinkStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "remote_db")
  (Whitespace " ")
  (KeywordConnect "CONNECT")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "app_user")
  (Whitespace " ")
  (KeywordIdentified "IDENTIFIED")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Identifier "secret")
  (Whitespace " ")
  (KeywordUsing "USING")
  (StringLiteral
    (Whitespace " ")
    (String "'tns_alias'")))"#
  );
}

#[test]
fn oracle__create_database_link__using_only__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE DATABASE LINK remote_db USING 'tns_alias'",
    r#"(CreateDatabaseLinkStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "remote_db")
  (Whitespace " ")
  (KeywordUsing "USING")
  (StringLiteral
    (Whitespace " ")
    (String "'tns_alias'")))"#
  );
}

#[test]
fn oracle__create_database_link__public__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE PUBLIC DATABASE LINK remote_db CONNECT TO app_user IDENTIFIED BY secret USING 'tns_alias'",
    r#"(CreateDatabaseLinkStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPublic "PUBLIC")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "remote_db")
  (Whitespace " ")
  (KeywordConnect "CONNECT")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "app_user")
  (Whitespace " ")
  (KeywordIdentified "IDENTIFIED")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Identifier "secret")
  (Whitespace " ")
  (KeywordUsing "USING")
  (StringLiteral
    (Whitespace " ")
    (String "'tns_alias'")))"#
  );
}
