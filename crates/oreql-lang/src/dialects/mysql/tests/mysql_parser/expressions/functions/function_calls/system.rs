use super::*;

/// VERSION function call with no arguments
#[test]
fn mysql__function_calls__with_version__should_parse() {
  assert_expression!(
    MysqlDialect,
    "VERSION()",
    r#"(FunctionCall
  (Identifier "VERSION")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* CONCAT */

/// LAST_INSERT_ID function call with no arguments
#[test]
fn mysql__function_calls__with_last_insert_id__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LAST_INSERT_ID()",
    r#"(FunctionCall
  (Identifier "LAST_INSERT_ID")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* IFNULL */

/// UUID function with no arguments
#[test]
fn mysql__function_calls__uuid__should_parse() {
  assert_expression!(
    MysqlDialect,
    "UUID()",
    r#"(FunctionCall
  (KeywordUuid "UUID")
  (LParen "(")
  (RParen ")"))"#
  );
}
