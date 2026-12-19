use super::*;

/// NOW function call with no arguments
#[test]
fn mysql__function_calls__with_now__should_parse() {
  assert_expression!(
    MysqlDialect,
    "NOW()",
    r#"(CallExpression
  (Identifier "NOW")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* VERSION */

/// DATE function call with one argument
#[test]
fn mysql__function_calls__with_date__should_parse() {
  assert_expression!(
    MysqlDialect,
    "DATE('2024-01-01')",
    r#"(CallExpression
  (KeywordDate "DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (RParen ")"))"#
  );
}

/* LAST_INSERT_ID */

/// CURDATE function with no arguments
#[test]
fn mysql__function_calls__curdate__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CURDATE()",
    r#"(CallExpression
  (Identifier "CURDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* UNIX_TIMESTAMP */

/// UNIX_TIMESTAMP function with no arguments
#[test]
fn mysql__function_calls__unix_timestamp__should_parse() {
  assert_expression!(
    MysqlDialect,
    "UNIX_TIMESTAMP()",
    r#"(CallExpression
  (Identifier "UNIX_TIMESTAMP")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* UUID */
