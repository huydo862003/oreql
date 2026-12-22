use super::*;

/// ABS - ISO SQL T621 numeric function
#[test]
fn base__function_calls__abs__should_parse() {
  assert_expression!(
    "ABS(x)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// FLOOR - ISO SQL T621 numeric function
#[test]
fn base__function_calls__floor__should_parse() {
  assert_expression!(
    "FLOOR(x)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// CEIL - ISO SQL T621 numeric function (also CEILING in many dialects)
#[test]
fn base__function_calls__ceil__should_parse() {
  assert_expression!(
    "CEIL(x)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// CEILING - ISO SQL T621 numeric function (alias for CEIL)
#[test]
fn base__function_calls__ceiling__should_parse() {
  assert_expression!(
    "CEILING(x)",
    r#"(CallExpression
  (Identifier "CEILING")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// POWER - ISO SQL T621 numeric function
#[test]
fn base__function_calls__power__should_parse() {
  assert_expression!(
    "POWER(2, 10)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

/// SQRT - ISO SQL T621 numeric function
#[test]
fn base__function_calls__sqrt__should_parse() {
  assert_expression!(
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// SIGN - SQL numeric function
#[test]
fn base__function_calls__sign__should_parse() {
  assert_expression!(
    "SIGN(x)",
    r#"(CallExpression
  (Identifier "SIGN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// EXP - ISO SQL T621 numeric function
#[test]
fn base__function_calls__exp__should_parse() {
  assert_expression!(
    "EXP(x)",
    r#"(CallExpression
  (Identifier "EXP")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// LN - ISO SQL T621 natural logarithm
#[test]
fn base__function_calls__ln__should_parse() {
  assert_expression!(
    "LN(x)",
    r#"(CallExpression
  (Identifier "LN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// LOG10 - SQL logarithm base 10
#[test]
fn base__function_calls__log10__should_parse() {
  assert_expression!(
    "LOG10(x)",
    r#"(CallExpression
  (Identifier "LOG10")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// LOG - ISO SQL T623 general logarithm (two-argument form)
#[test]
fn base__function_calls__log_two_arg__should_parse() {
  assert_expression!(
    "LOG(2, x)",
    r#"(CallExpression
  (Identifier "LOG")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ROUND - ISO SQL T621 rounding function
#[test]
fn base__function_calls__round__should_parse() {
  assert_expression!(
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

/// MOD - ISO SQL T441 modulo infix operator (x MOD y form)
#[test]
fn base__function_calls__mod__should_parse() {
  assert_expression!(
    "x MOD 3",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (KeywordMod "MOD"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}
