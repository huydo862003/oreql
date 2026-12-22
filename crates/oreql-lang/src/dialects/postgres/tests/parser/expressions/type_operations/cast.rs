use super::*;

/// CAST to INTEGER
#[test]
fn postgres__cast__integer__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CAST(x AS INTEGER)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

/// CAST to VARCHAR with length
#[test]
fn postgres__cast__varchar__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CAST(y AS VARCHAR(255))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "y")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "255"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__cast__double_precision__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CAST(x AS DOUBLE PRECISION)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDoublePrecision "DOUBLE PRECISION")))
  (RParen ")"))"#
  );
}
