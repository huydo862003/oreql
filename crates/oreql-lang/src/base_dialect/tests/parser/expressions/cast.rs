use super::*;

/// CONVERT with USING - ISO SQL character set conversion
#[test]
fn base__cast__convert_using__should_parse() {
  assert_expression!(
    "CONVERT(name USING utf8)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (Identifier "name")
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "utf8"))
  (RParen ")"))"#
  );
}

/// CONVERT with type - T-SQL/MySQL variant with comma syntax
#[test]
fn base__cast__convert_as_type__should_parse() {
  assert_expression!(
    "CONVERT(42, BIGINT)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (NumberLiteral
      (Number "42"))
    (Comma ",")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

/// CAST expression
#[test]
fn base__cast__cast_expression__should_parse() {
  assert_expression!(
    "CAST(x AS INT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Data type with parenthesized parameters
#[test]
fn base__cast__cast_varchar_255__should_parse() {
  assert_expression!(
    "CAST(x AS VARCHAR(255))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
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
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Data type with angle bracket type arguments
#[test]
fn base__cast__cast_array_int__should_parse() {
  assert_expression!(
    "CAST(x AS ARRAY<INT>)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordInt "INT"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

#[test]
fn base__cast__cast_and_try_cast_with_format__should_parse() {
  assert_expression!(
    "CAST(d AS STRING FORMAT 'YYYY-MM-DD')",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "d")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING"))
    (FormatClause
      (Whitespace " ")
      (KeywordFormat "FORMAT")
      (StringLiteral
        (Whitespace " ")
        (String "'YYYY-MM-DD'"))))
  (RParen ")"))"#
  );

  assert_expression!(
    "TRY_CAST(d AS DATE FORMAT 'YYYY-MM-DD')",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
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
        (String "'YYYY-MM-DD'"))))
  (RParen ")"))"#
  );
}
