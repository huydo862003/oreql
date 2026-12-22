use super::*;

#[test]
fn tsql__commands__create_server_role__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVER ROLE app_srv_role AUTHORIZATION sa",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "app_srv_role")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "sa"))"#
  );
}

#[test]
fn tsql__commands__alter_server_role_add_member__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER SERVER ROLE app_srv_role ADD MEMBER app_login",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "app_srv_role")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (Identifier "app_login"))"#
  );
}

#[test]
fn tsql__commands__security__create_server_role__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVER ROLE monitoring_role",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "monitoring_role"))"#
  );
}
