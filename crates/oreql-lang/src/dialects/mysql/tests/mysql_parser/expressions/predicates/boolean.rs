use super::*;

/* boolean TRUE */

/// Boolean TRUE literal
#[test]
fn mysql__boolean__with_true_literal__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

/* boolean FALSE */

/// Boolean FALSE literal
#[test]
fn mysql__boolean__with_false_literal__should_parse() {
  assert_expression!(
    MysqlDialect,
    "FALSE",
    r#"(BooleanLiteral
  (KeywordFalse "FALSE"))"#
  );
}
