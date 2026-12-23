use super::*;

#[test]
fn redshift__getdate__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "GETDATE()",
    r#"(CallExpression
  (Identifier "GETDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__sysdate__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SYSDATE",
    r#"(Identifier "SYSDATE")"#
  );
}

#[test]
fn redshift__current_date__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn redshift__current_timestamp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}

#[test]
fn redshift__timeofday__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TIMEOFDAY()",
    r#"(CallExpression
  (Identifier "TIMEOFDAY")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__now__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NOW()",
    r#"(CallExpression
  (Identifier "NOW")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__current_time__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}

#[test]
fn redshift__sysdate_no_parens__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SYSDATE",
    r#"(Identifier "SYSDATE")"#
  );
}

#[test]
fn redshift__current_date_no_parens__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn redshift__current_timestamp_no_parens__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}

#[test]
fn redshift__current_time_no_parens__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}
