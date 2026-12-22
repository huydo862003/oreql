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

#[test]
fn mysql__upper__should_parse() {
  assert_expression!(
    MysqlDialect,
    "UPPER(name)",
    r#"(CallExpression
  (Identifier "UPPER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__lower__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LOWER(name)",
    r#"(CallExpression
  (Identifier "LOWER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__round__should_parse() {
  assert_expression!(
    MysqlDialect,
    "ROUND(x, 2)",
    r#"(CallExpression
  (Identifier "ROUND")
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
fn mysql__abs__should_parse() {
  assert_expression!(
    MysqlDialect,
    "ABS(x)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__floor__should_parse() {
  assert_expression!(
    MysqlDialect,
    "FLOOR(x)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__ceil__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CEIL(x)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__power__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__sqrt__should_parse() {
  assert_expression!(
    MysqlDialect,
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__concat_func__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONCAT(a, ' ', b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
#[test]
fn mysql__locate__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LOCATE('x', col)",
    r#"(CallExpression
  (Identifier "LOCATE")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}
#[test]
fn mysql__left__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LEFT(col, 5)",
    r#"(CallExpression
  (KeywordLeft "LEFT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}
#[test]
fn mysql__right__should_parse() {
  assert_expression!(
    MysqlDialect,
    "RIGHT(col, 5)",
    r#"(CallExpression
  (KeywordRight "RIGHT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__lpad__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__rpad__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__repeat__should_parse() {
  assert_expression!(
    MysqlDialect,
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

#[test]
fn mysql__md5__should_parse() {
  assert_expression!(
    MysqlDialect,
    "MD5('hello')",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__position__should_parse() {
  assert_expression!(
    MysqlDialect,
    "POSITION('hello' IN col)",
    r#"(CallExpression
  (KeywordPosition "POSITION")
  (LParen "(")
  (PositionArgumentSpecialForm
    (StringLiteral
      (String "'hello'"))
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__bit_and__should_parse() {
  assert_expression!(
    MysqlDialect,
    "BIT_AND(flags)",
    r#"(CallExpression
  (Identifier "BIT_AND")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__bit_or__should_parse() {
  assert_expression!(
    MysqlDialect,
    "BIT_OR(flags)",
    r#"(CallExpression
  (Identifier "BIT_OR")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim_both__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(BOTH ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordBoth "BOTH")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim_leading__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(LEADING ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordLeading "LEADING")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim_trailing__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(TRAILING ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordTrailing "TRAILING")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__substring_from_for__should_parse() {
  assert_expression!(
    MysqlDialect,
    "SUBSTRING(str FROM 1 FOR 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "str")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__overlay__should_parse() {
  assert_expression!(
    MysqlDialect,
    "OVERLAY(str PLACING 'x' FROM 2 FOR 3)",
    r#"(CallExpression
  (KeywordOverlay "OVERLAY")
  (LParen "(")
  (OverlayArgumentSpecialForm
    (Identifier "str")
    (Whitespace " ")
    (KeywordPlacing "PLACING")
    (StringLiteral
      (Whitespace " ")
      (String "'x'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "3")))
  (RParen ")"))"#
  );
}
