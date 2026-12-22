use super::*;

/// NVL - Oracle null value function
#[test]
fn oracle__functions__nvl__should_parse() {
  assert_expression!(
    OracleDialect,
    "NVL(a, 0)",
    r#"(CallExpression
  (Identifier "NVL")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// NVL2 - Oracle extended null value function
#[test]
fn oracle__functions__nvl2__should_parse() {
  assert_expression!(
    OracleDialect,
    "NVL2(a, 'yes', 'no')",
    r#"(CallExpression
  (Identifier "NVL2")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'yes'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'no'"))
  (RParen ")"))"#
  );
}

/// DECODE - Oracle conditional function
#[test]
fn oracle__functions__decode__should_parse() {
  assert_expression!(
    OracleDialect,
    "DECODE(status, 1, 'active', 2, 'inactive', 'unknown')",
    r#"(CallExpression
  (Identifier "DECODE")
  (LParen "(")
  (Identifier "status")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'active'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'inactive'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'unknown'"))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__expression__coalesce__should_parse() {
  assert_expression!(
    OracleDialect,
    "COALESCE(a, b, NULL)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL"))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__expression__trim_leading__should_parse() {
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
fn oracle__nullif__should_parse() {
  assert_expression!(
    OracleDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__greatest__should_parse() {
  assert_expression!(
    OracleDialect,
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__least__should_parse() {
  assert_expression!(
    OracleDialect,
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__substring__should_parse() {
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
fn oracle__length__should_parse() {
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
fn oracle__round__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__abs__should_parse() {
  assert_expression!(
    OracleDialect,
    "ABS(x)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__floor__should_parse() {
  assert_expression!(
    OracleDialect,
    "FLOOR(x)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__ceil__should_parse() {
  assert_expression!(
    OracleDialect,
    "CEIL(x)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__power__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__sqrt__should_parse() {
  assert_expression!(
    OracleDialect,
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__count_distinct__should_parse() {
  assert_expression!(
    OracleDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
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
fn oracle__concat_func__should_parse() {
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
fn oracle__charindex__should_parse() {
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
fn oracle__trunc__should_parse() {
  assert_expression!(
    OracleDialect,
    "TRUNC(x, 2)",
    r#"(CallExpression
  (Identifier "TRUNC")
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
fn oracle__sign__should_parse() {
  assert_expression!(
    OracleDialect,
    "SIGN(x)",
    r#"(CallExpression
  (Identifier "SIGN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}
#[test]
fn oracle__instr__should_parse() {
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
fn oracle__coalesce_null_first__should_parse() {
  assert_expression!(
    OracleDialect,
    "COALESCE(NULL, a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (NullLiteral
    (KeywordNull "NULL"))
  (Comma ",")
  (Whitespace " ")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__lpad__should_parse() {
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
fn oracle__rpad__should_parse() {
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
fn oracle__repeat__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__extract__should_parse() {
  assert_expression!(
    OracleDialect,
    "EXTRACT(YEAR FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}
