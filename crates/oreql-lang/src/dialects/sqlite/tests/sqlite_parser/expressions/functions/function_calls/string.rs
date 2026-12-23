use super::*;

/// INSTR function call with string literal needle
#[test]
fn sqlite__instr__basic__should_parse() {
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

/// UNHEX function call with two arguments
#[test]
fn sqlite__unhex__basic__should_parse() {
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

#[test]
fn sqlite__substr__basic__should_parse() {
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
fn sqlite__trim__basic__should_parse() {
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
fn sqlite__length__basic__should_parse() {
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
fn sqlite__concat_func__basic__should_parse() {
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
fn sqlite__printf__basic__should_parse() {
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
fn sqlite__lpad__basic__should_parse() {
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
fn sqlite__rpad__basic__should_parse() {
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
fn sqlite__repeat__basic__should_parse() {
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

#[test]
fn sqlite__md5__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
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
fn sqlite__position__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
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
fn sqlite__trim__both__should_parse() {
  assert_expression!(
    SqliteDialect,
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
    (KeywordStr "str"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__trim__leading__should_parse() {
  assert_expression!(
    SqliteDialect,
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
    (KeywordStr "str"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__trim__trailing__should_parse() {
  assert_expression!(
    SqliteDialect,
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
    (KeywordStr "str"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__substring__from_for__should_parse() {
  assert_expression!(
    SqliteDialect,
    "SUBSTRING(str FROM 1 FOR 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (KeywordStr "str")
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
fn sqlite__overlay__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "OVERLAY(str PLACING 'x' FROM 2 FOR 3)",
    r#"(CallExpression
  (KeywordOverlay "OVERLAY")
  (LParen "(")
  (OverlayArgumentSpecialForm
    (KeywordStr "str")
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
