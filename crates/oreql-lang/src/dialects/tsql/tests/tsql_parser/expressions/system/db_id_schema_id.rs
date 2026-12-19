use super::*;

#[test]
fn tsql__expressions__db_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DB_ID('app_db')",
    r#"(CallExpression
  (Identifier "DB_ID")
  (LParen "(")
  (StringLiteral
    (String "'app_db'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__schema_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SCHEMA_ID('dbo')",
    r#"(CallExpression
  (Identifier "SCHEMA_ID")
  (LParen "(")
  (StringLiteral
    (String "'dbo'"))
  (RParen ")"))"#
  );
}
