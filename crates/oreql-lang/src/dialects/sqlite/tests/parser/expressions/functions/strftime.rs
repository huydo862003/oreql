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

#[test]
fn sqlite__expr__strftime__year__should_parse() {
  assert_expression!(
    SqliteDialect,
    "strftime('%Y', date)",
    r#"(CallExpression
  (Identifier "strftime")
  (LParen "(")
  (StringLiteral
    (String "'%Y'"))
  (Comma ",")
  (Whitespace " ")
  (KeywordDate "date")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__expr__strftime__now__should_parse() {
  assert_expression!(
    SqliteDialect,
    "strftime('%Y-%m-%d', 'now')",
    r#"(CallExpression
  (Identifier "strftime")
  (LParen "(")
  (StringLiteral
    (String "'%Y-%m-%d'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'now'"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__expr__strftime__with_modifier__should_parse() {
  assert_expression!(
    SqliteDialect,
    "strftime('%Y', date, 'start of month')",
    r#"(CallExpression
  (Identifier "strftime")
  (LParen "(")
  (StringLiteral
    (String "'%Y'"))
  (Comma ",")
  (Whitespace " ")
  (KeywordDate "date")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'start of month'"))
  (RParen ")"))"#
  );
}
