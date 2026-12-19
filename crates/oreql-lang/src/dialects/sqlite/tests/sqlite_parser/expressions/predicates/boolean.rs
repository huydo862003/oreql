use super::*;

/* boolean TRUE */

/// Boolean TRUE literal
#[test]
fn sqlite__boolean__with_true_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

/* boolean FALSE */

/// Boolean FALSE literal
#[test]
fn sqlite__boolean__with_false_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "FALSE",
    r#"(BooleanLiteral
  (KeywordFalse "FALSE"))"#
  );
}
