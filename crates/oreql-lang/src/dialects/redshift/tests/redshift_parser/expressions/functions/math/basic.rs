use super::*;

#[test]
fn redshift__abs__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ABS(col)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__round__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ROUND(col, 2)",
    r#"(CallExpression
  (Identifier "ROUND")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__floor__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FLOOR(col)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__ceil__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CEIL(col)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trunc__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRUNC(col, 2)",
    r#"(CallExpression
  (Identifier "TRUNC")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__sqrt__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SQRT(col)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__power__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "POWER(col, 2)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__log__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LOG(col)",
    r#"(CallExpression
  (Identifier "LOG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__sign__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SIGN(col)",
    r#"(CallExpression
  (Identifier "SIGN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__exp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EXP(col)",
    r#"(CallExpression
  (Identifier "EXP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__random__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "RANDOM()",
    r#"(CallExpression
  (Identifier "RANDOM")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__pi__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "PI()",
    r#"(CallExpression
  (Identifier "PI")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__cbrt__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CBRT(27.0)",
    r#"(CallExpression
  (Identifier "CBRT")
  (LParen "(")
  (NumberLiteral
    (Number "27.0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__ln__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LN(col)",
    r#"(CallExpression
  (Identifier "LN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__log2__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LOG(2, col)",
    r#"(CallExpression
  (Identifier "LOG")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__mod__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "10 MOD 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "10"))
  (Operator
    (Whitespace " ")
    (KeywordMod "MOD"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn redshift__trunc_with_precision__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRUNC(3.14159, 2)",
    r#"(CallExpression
  (Identifier "TRUNC")
  (LParen "(")
  (NumberLiteral
    (Number "3.14159"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__round_with_precision__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ROUND(3.14159, 2)",
    r#"(CallExpression
  (Identifier "ROUND")
  (LParen "(")
  (NumberLiteral
    (Number "3.14159"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__log10__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LOG(10, col)",
    r#"(CallExpression
  (Identifier "LOG")
  (LParen "(")
  (NumberLiteral
    (Number "10"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__dlog1__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DLOG1(col)",
    r#"(CallExpression
  (Identifier "DLOG1")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__dlog10__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DLOG10(col)",
    r#"(CallExpression
  (Identifier "DLOG10")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
