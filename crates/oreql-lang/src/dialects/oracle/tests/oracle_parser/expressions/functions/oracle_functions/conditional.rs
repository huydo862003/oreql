use super::*;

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
fn oracle__coalesce__basic__should_parse() {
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
fn oracle__nullif__basic__should_parse() {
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
fn oracle__greatest__basic__should_parse() {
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
fn oracle__least__basic__should_parse() {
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
fn oracle__coalesce_null_first__basic__should_parse() {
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
