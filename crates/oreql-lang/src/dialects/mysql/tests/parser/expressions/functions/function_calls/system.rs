use super::*;

/// VERSION function call with no arguments
#[test]
fn mysql__with_version__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "VERSION()",
    r#"(CallExpression
  (Identifier "VERSION")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* IFNULL */

/// UUID function with no arguments
#[test]
fn mysql__uuid__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "UUID()",
    r#"(CallExpression
  (KeywordUuid "UUID")
  (LParen "(")
  (RParen ")"))"#
  );
}
