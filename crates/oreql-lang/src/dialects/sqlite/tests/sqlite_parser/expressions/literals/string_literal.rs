use super::*;

/* string literal */

/// Single quoted string literal
#[test]
fn sqlite__string_literal__with_single_quotes__should_parse() {
  assert_expression!(
    SqliteDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}
