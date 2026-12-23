use super::*;

#[test]
fn oracle__round__basic__should_parse() {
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
fn oracle__abs__basic__should_parse() {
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
fn oracle__floor__basic__should_parse() {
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
fn oracle__ceil__basic__should_parse() {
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
fn oracle__power__basic__should_parse() {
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
fn oracle__sqrt__basic__should_parse() {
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
fn oracle__count_distinct__basic__should_parse() {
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
fn oracle__trunc__basic__should_parse() {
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
fn oracle__sign__basic__should_parse() {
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
fn oracle__extract__basic__should_parse() {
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
