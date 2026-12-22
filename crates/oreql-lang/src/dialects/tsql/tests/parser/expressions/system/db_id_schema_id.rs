use super::*;

#[test]
fn tsql__db_id__basic__should_parse() {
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
