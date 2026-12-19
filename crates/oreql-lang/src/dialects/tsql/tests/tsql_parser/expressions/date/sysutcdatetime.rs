use super::*;

#[test]
fn tsql__expressions__sysutcdatetime__should_parse() {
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
fn tsql__expressions__current_timestamp__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}
