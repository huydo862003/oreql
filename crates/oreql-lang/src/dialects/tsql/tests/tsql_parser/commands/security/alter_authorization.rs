use super::*;

#[test]
fn tsql__commands__alter_authorization__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER AUTHORIZATION ON SCHEMA::sales TO dbo",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (DColon "::")
  (Identifier "sales")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "dbo"))"#
  );
}
