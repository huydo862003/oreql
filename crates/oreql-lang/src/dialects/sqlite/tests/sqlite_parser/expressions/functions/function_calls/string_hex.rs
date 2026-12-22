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

#[test]
fn sqlite__substr__should_parse() {
  assert_expression!(
    SqliteDialect,
    "SUBSTR(col, 1, 5)",
    r#"(CallExpression
  (Identifier "SUBSTR")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__trim__should_parse() {
  assert_expression!(
    SqliteDialect,
    "TRIM(' hello ')",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (StringLiteral
      (String "' hello '")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__length__should_parse() {
  assert_expression!(
    SqliteDialect,
    "LENGTH(col)",
    r#"(CallExpression
  (Identifier "LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__power__should_parse() {
  assert_expression!(
    SqliteDialect,
    "POWER(x, 2)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__sqrt__should_parse() {
  assert_expression!(
    SqliteDialect,
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__concat_func__should_parse() {
  assert_expression!(
    SqliteDialect,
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
#[test]
fn sqlite__instr__should_parse() {
  assert_expression!(
    SqliteDialect,
    "INSTR(col, 'x')",
    r#"(CallExpression
  (Identifier "INSTR")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'x'"))
  (RParen ")"))"#
  );
}
#[test]
fn sqlite__printf__should_parse() {
  assert_expression!(
    SqliteDialect,
    "PRINTF('%s', col)",
    r#"(CallExpression
  (Identifier "PRINTF")
  (LParen "(")
  (StringLiteral
    (String "'%s'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__lpad__should_parse() {
  assert_expression!(
    SqliteDialect,
    "LPAD(col, 10, '0')",
    r#"(CallExpression
  (Identifier "LPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__rpad__should_parse() {
  assert_expression!(
    SqliteDialect,
    "RPAD(col, 10, ' ')",
    r#"(CallExpression
  (Identifier "RPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__repeat__should_parse() {
  assert_expression!(
    SqliteDialect,
    "REPEAT('x', 5)",
    r#"(CallExpression
  (Identifier "REPEAT")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}
