use super::*;

/// DATE function call with no arguments
#[test]
fn sqlite__function_calls__with_date__should_parse() {
  assert_expression!(
    SqliteDialect,
    "DATE()",
    r#"(CallExpression
  (Identifier "DATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* TYPEOF */

/// DATETIME function call with no arguments
#[test]
fn sqlite__function_calls__with_datetime__should_parse() {
  assert_expression!(
    SqliteDialect,
    "DATETIME()",
    r#"(CallExpression
  (Identifier "DATETIME")
  (LParen "(")
  (RParen ")"))"#
  );
}
