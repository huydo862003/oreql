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
fn tsql__commands__security__create_role__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ROLE read_only_role",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "read_only_role"))"#
  );
}
