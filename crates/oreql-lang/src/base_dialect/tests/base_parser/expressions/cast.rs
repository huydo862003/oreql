use super::*;

/// CAST expression
#[test]
fn base__cast__cast_expression__should_parse() {
  assert_expression!(
    "CAST(x AS INT)",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (RParen ")"))"#
  );
}

/// Data type with parenthesized parameters
#[test]
fn base__cast__cast_varchar_255__should_parse() {
  assert_expression!(
    "CAST(x AS VARCHAR(255))",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "255"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Data type with angle bracket type arguments
#[test]
fn base__cast__cast_array_int__should_parse() {
  assert_expression!(
    "CAST(x AS ARRAY<INT>)",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (Lt "<")
    (DataType
      (KeywordInt "INT"))
    (Gt ">"))
  (RParen ")"))"#
  );
}

#[test]
fn base__cast__cast_and_try_cast_with_format__should_parse() {
  assert_expression!(
    "CAST(d AS STRING FORMAT 'YYYY-MM-DD')",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (Identifier "d")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordText "STRING"))
  (FormatClause
    (Whitespace " ")
    (KeywordFormat "FORMAT")
    (StringLiteral
      (Whitespace " ")
      (String "'YYYY-MM-DD'")))
  (RParen ")"))"#
  );

  assert_expression!(
    "TRY_CAST(d AS DATE FORMAT 'YYYY-MM-DD')",
    r#"(TryCastExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (Identifier "d")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordDate "DATE"))
  (FormatClause
    (Whitespace " ")
    (KeywordFormat "FORMAT")
    (StringLiteral
      (Whitespace " ")
      (String "'YYYY-MM-DD'")))
  (RParen ")"))"#
  );
}
