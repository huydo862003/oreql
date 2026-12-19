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
