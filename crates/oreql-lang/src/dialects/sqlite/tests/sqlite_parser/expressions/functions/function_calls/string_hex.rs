use super::*;

/// INSTR function call with two arguments
#[test]
fn sqlite__function_calls__with_instr__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* SQLITE_VERSION */

/// UNHEX function call with two arguments
#[test]
fn sqlite__function_calls__with_unhex__should_parse() {
  assert_expression!(
    SqliteDialect,
    "UNHEX(a, b)",
    r#"(CallExpression
  (Identifier "UNHEX")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* DATE */
