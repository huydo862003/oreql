use super::*;

#[test]
fn redshift__sin__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SIN(col)",
    r#"(CallExpression
  (Identifier "SIN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cos__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COS(col)",
    r#"(CallExpression
  (Identifier "COS")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__tan__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TAN(col)",
    r#"(CallExpression
  (Identifier "TAN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__asin__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ASIN(col)",
    r#"(CallExpression
  (Identifier "ASIN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__acos__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ACOS(col)",
    r#"(CallExpression
  (Identifier "ACOS")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__atan__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ATAN(col)",
    r#"(CallExpression
  (Identifier "ATAN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__atan2__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ATAN2(col, 1.0)",
    r#"(CallExpression
  (Identifier "ATAN2")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1.0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cot__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COT(col)",
    r#"(CallExpression
  (Identifier "COT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__radians__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "RADIANS(col)",
    r#"(CallExpression
  (Identifier "RADIANS")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__degrees__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DEGREES(col)",
    r#"(CallExpression
  (Identifier "DEGREES")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
