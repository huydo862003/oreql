use super::*;

#[test]
fn tsql__sysdatetime__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SYSDATETIME()",
    r#"(CallExpression
  (Identifier "SYSDATETIME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__getutcdate__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GETUTCDATE()",
    r#"(CallExpression
  (Identifier "GETUTCDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__current_date__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn tsql__current_time__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}
