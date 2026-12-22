use super::*;

/// Oracle CREATE DATABASE LINK
#[test]
fn oracle__create_database_link__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE DATABASE LINK dbl CONNECT TO myuser IDENTIFIED BY mypw USING 'mydb'",
    r#"(CreateDatabaseLinkStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "dbl")
  (Whitespace " ")
  (KeywordConnect "CONNECT")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myuser")
  (Whitespace " ")
  (KeywordIdentified "IDENTIFIED")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Identifier "mypw")
  (Whitespace " ")
  (KeywordUsing "USING")
  (StringLiteral
    (Whitespace " ")
    (String "'mydb'")))"#
  );
}
