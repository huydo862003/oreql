use super::*;

#[test]
fn tsql__commands__set_identity_insert_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET IDENTITY_INSERT dbo.t ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordIdentityInsert "IDENTITY_INSERT")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

#[test]
fn tsql__commands__set_identity_insert_off__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET IDENTITY_INSERT dbo.t OFF",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordIdentityInsert "IDENTITY_INSERT")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (Identifier "OFF"))"#
  );
}
