use super::*;

/// CONCAT function call with two arguments
#[test]
fn mysql__function_calls__with_concat__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* LENGTH */

/// LENGTH function call with one argument
#[test]
fn mysql__function_calls__with_length__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LENGTH(x)",
    r#"(CallExpression
  (Identifier "LENGTH")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/* INSTR */

/// INSTR function call with two arguments
#[test]
fn mysql__function_calls__with_instr__should_parse() {
  assert_expression!(
    MysqlDialect,
    "INSTR(haystack, needle)",
    r#"(CallExpression
  (Identifier "INSTR")
  (LParen "(")
  (Identifier "haystack")
  (Comma ",")
  (Whitespace " ")
  (Identifier "needle")
  (RParen ")"))"#
  );
}

/* DATE */

/// SUBSTR with three arguments
#[test]
fn mysql__function_calls__substr__should_parse() {
  assert_expression!(
    MysqlDialect,
    "SUBSTR(s, 1, 3)",
    r#"(CallExpression
  (Identifier "SUBSTR")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/* REPLACE */

/// REPLACE function - REPLACE is a recognized keyword
#[test]
fn mysql__function_calls__replace__should_parse() {
  assert_expression!(
    MysqlDialect,
    "REPLACE(s, 'a', 'b')",
    r#"(CallExpression
  (KeywordReplace "REPLACE")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (RParen ")"))"#
  );
}

/* CURDATE */
