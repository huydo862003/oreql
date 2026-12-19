use super::*;

/* CURRENT_TIME */

/// CURRENT_TIME keyword parsed as function call
#[test]
fn sqlite__temporal__with_current_time__should_parse() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}

/* CURRENT_DATE */

/// CURRENT_DATE keyword parsed as function call
#[test]
fn sqlite__temporal__with_current_date__should_parse() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

/* CURRENT_TIMESTAMP */

/// CURRENT_TIMESTAMP keyword parsed as function call
#[test]
fn sqlite__temporal__with_current_timestamp__should_parse() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}
