use super::*;

#[test]
fn base__function_calls__current_date__should_parse() {
  assert_expression!(
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn base__function_calls__current_timestamp__should_parse() {
  assert_expression!(
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}

#[test]
fn base__function_calls__current_time__should_parse() {
  assert_expression!(
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}

/// LOCALTIME - ISO SQL F051-07 (session local time without timezone)
#[test]
fn base__function_calls__localtime__should_parse() {
  assert_expression!(
    "LOCALTIME",
    r#"(CallExpression
  (KeywordLocaltime "LOCALTIME"))"#
  );
}

/// LOCALTIMESTAMP - ISO SQL F051-08 (session local timestamp without timezone)
#[test]
fn base__function_calls__localtimestamp__should_parse() {
  assert_expression!(
    "LOCALTIMESTAMP",
    r#"(CallExpression
  (KeywordLocaltimestamp "LOCALTIMESTAMP"))"#
  );
}
