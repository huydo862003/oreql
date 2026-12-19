use super::*;

/* string literal */

/// Single quoted string literal
#[test]
fn mysql__string_literal__with_single_quotes__should_parse() {
  assert_expression!(
    MysqlDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}
