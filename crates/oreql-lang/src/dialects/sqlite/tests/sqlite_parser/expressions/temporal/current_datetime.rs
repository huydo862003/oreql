use super::*;

/* CURRENT_TIME */

/// CURRENT_TIME keyword parsed as function call
#[test]
fn sqlite__temporal__with_current_time__should_parse() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_TIME",
    r#"(FunctionCall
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
    r#"(FunctionCall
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
    r#"(FunctionCall
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}
