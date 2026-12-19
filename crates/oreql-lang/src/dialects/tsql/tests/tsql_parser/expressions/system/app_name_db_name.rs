use super::*;

#[test]
fn tsql__expressions__app_name__should_parse() {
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
fn tsql__expressions__db_name__should_parse() {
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
fn tsql__expressions__suser_sname__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SUSER_SNAME()",
    r#"(CallExpression
  (Identifier "SUSER_SNAME")
  (LParen "(")
  (RParen ")"))"#
  );
}
