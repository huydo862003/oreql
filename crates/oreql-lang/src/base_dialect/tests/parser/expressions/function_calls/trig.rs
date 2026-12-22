use super::*;

/// SIN - ISO SQL T622 trigonometric function
#[test]
fn base__function_calls__sin__should_parse() {
  assert_expression!(
    "SIN(x)",
    r#"(CallExpression
  (Identifier "SIN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// COS - ISO SQL T622 trigonometric function
#[test]
fn base__function_calls__cos__should_parse() {
  assert_expression!(
    "COS(x)",
    r#"(CallExpression
  (Identifier "COS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// TAN - ISO SQL T622 trigonometric function
#[test]
fn base__function_calls__tan__should_parse() {
  assert_expression!(
    "TAN(x)",
    r#"(CallExpression
  (Identifier "TAN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ASIN - ISO SQL T622 inverse trigonometric function
#[test]
fn base__function_calls__asin__should_parse() {
  assert_expression!(
    "ASIN(x)",
    r#"(CallExpression
  (Identifier "ASIN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ACOS - ISO SQL T622 inverse trigonometric function
#[test]
fn base__function_calls__acos__should_parse() {
  assert_expression!(
    "ACOS(x)",
    r#"(CallExpression
  (Identifier "ACOS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ATAN - ISO SQL T622 inverse trigonometric function
#[test]
fn base__function_calls__atan__should_parse() {
  assert_expression!(
    "ATAN(x)",
    r#"(CallExpression
  (Identifier "ATAN")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ATAN2 - ISO SQL T622 two-argument arctangent
#[test]
fn base__function_calls__atan2__should_parse() {
  assert_expression!(
    "ATAN(y, x)",
    r#"(CallExpression
  (Identifier "ATAN")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// SINH - ISO SQL T622 hyperbolic sine
#[test]
fn base__function_calls__sinh__should_parse() {
  assert_expression!(
    "SINH(x)",
    r#"(CallExpression
  (Identifier "SINH")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// COSH - ISO SQL T622 hyperbolic cosine
#[test]
fn base__function_calls__cosh__should_parse() {
  assert_expression!(
    "COSH(x)",
    r#"(CallExpression
  (Identifier "COSH")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// TANH - ISO SQL T622 hyperbolic tangent
#[test]
fn base__function_calls__tanh__should_parse() {
  assert_expression!(
    "TANH(x)",
    r#"(CallExpression
  (Identifier "TANH")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}
