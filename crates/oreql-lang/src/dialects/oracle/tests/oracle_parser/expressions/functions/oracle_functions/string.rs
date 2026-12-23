use super::*;

#[test]
fn oracle__trim_leading__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "TRIM(LEADING ' ' FROM s)",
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
    (Identifier "s"))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__substring__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__length__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "LENGTH(col)",
    r#"(CallExpression
  (Identifier "LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__concat__func__should_parse() {
  assert_expression!(
    OracleDialect,
    "CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__concat_func__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
#[test]
fn oracle__charindex__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CHARINDEX('x', col)",
    r#"(CallExpression
  (Identifier "CHARINDEX")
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
fn oracle__instr__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__lpad__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__rpad__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__repeat__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "REPEAT('x', 5)",
    r#"(CallExpression
  (KeywordRepeat "REPEAT")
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
