use super::*;

#[test]
fn oracle__sysdate__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "SYSDATE",
    r#"(Identifier "SYSDATE")"#
  );
}

#[test]
fn oracle__systimestamp__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "SYSTIMESTAMP",
    r#"(Identifier "SYSTIMESTAMP")"#
  );
}

#[test]
fn oracle__current_timestamp__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}

#[test]
fn oracle__current_date__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn oracle__current_time__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}
