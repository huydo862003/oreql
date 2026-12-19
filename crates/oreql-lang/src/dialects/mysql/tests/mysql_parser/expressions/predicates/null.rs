use super::*;

/* null literal */

/// NULL literal
#[test]
fn mysql__null__with_null_literal__should_parse() {
  assert_expression!(
    MysqlDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}
