use super::*;

#[test]
fn tsql__app_name__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "APP_NAME()",
    r#"(CallExpression
  (Identifier "APP_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__db_name__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DB_NAME()",
    r#"(CallExpression
  (Identifier "DB_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__suser_sname__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SUSER_SNAME()",
    r#"(CallExpression
  (Identifier "SUSER_SNAME")
  (LParen "(")
  (RParen ")"))"#
  );
}
