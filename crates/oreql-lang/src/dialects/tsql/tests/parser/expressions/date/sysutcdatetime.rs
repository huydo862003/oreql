use super::*;

#[test]
fn tsql__current_timestamp__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}
