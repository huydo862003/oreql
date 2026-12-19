use super::*;

/* STRFTIME */

/// STRFTIME function call with format and time string arguments
#[test]
fn sqlite__strftime__with_format_and_time__should_parse() {
  assert_expression!(
    SqliteDialect,
    "STRFTIME('%Y/%m/%d', 'now')",
    r#"(CallExpression
  (Identifier "STRFTIME")
  (LParen "(")
  (StringLiteral
    (String "'%Y/%m/%d'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'now'"))
  (RParen ")"))"#
  );
}
