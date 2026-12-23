use super::*;

#[test]
fn mysql__with_concat__basic__should_parse() {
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
fn mysql__with_length__basic__should_parse() {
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
fn mysql__with_instr__basic__should_parse() {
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
fn mysql__substr__basic__should_parse() {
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
fn mysql__replace__basic__should_parse() {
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
fn mysql__upper__basic__should_parse() {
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
fn mysql__lower__basic__should_parse() {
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
fn mysql__concat_func__basic__should_parse() {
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
fn mysql__locate__basic__should_parse() {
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
fn mysql__left__basic__should_parse() {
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
fn mysql__right__basic__should_parse() {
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
fn mysql__position__basic__should_parse() {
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
fn mysql__substring_from_for__basic__should_parse() {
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
fn mysql__overlay__basic__should_parse() {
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
