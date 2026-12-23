use super::*;

#[test]
fn tsql__commands__create_role__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ROLE app_role AUTHORIZATION dbo",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "app_role")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "dbo"))"#
  );
}

#[test]
fn tsql__commands__alter_role_add_member__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER ROLE app_role ADD MEMBER app_user",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "app_role")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (Identifier "app_user"))"#
  );
}
