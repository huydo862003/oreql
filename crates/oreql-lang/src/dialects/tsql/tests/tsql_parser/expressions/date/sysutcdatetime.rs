use super::*;

#[test]
fn tsql__sysutcdatetime__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SYSUTCDATETIME()",
    r#"(CallExpression
  (Identifier "SYSUTCDATETIME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__current_timestamp__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}
