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

#[test]
fn tsql__commands__security__alter_authorization__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER AUTHORIZATION ON OBJECT::dbo.t TO app_user",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (KeywordOn "ON")
  (DataType
    (Whitespace " ")
    (KeywordObject "OBJECT"))
  (DColon "::")
  (DotExpression
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "app_user"))"#
  );
}
