use super::*;

#[test]
fn tsql__convert_iso8601__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONVERT(NVARCHAR(30), GETDATE(), 126)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (CallExpression
      (KeywordNvarchar "NVARCHAR")
      (LParen "(")
      (NumberLiteral
        (Number "30"))
      (RParen ")"))
    (Comma ",")
    (DataType
      (Whitespace " ")
      (Identifier "GETDATE")
      (DataTypeParameter
        (LParen "(")
        (RParen ")")))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "126")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__try_cast_datetime2__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CAST('2026-12-17' AS DATETIME2)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (StringLiteral
      (String "'2026-12-17'"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDatetime2 "DATETIME2")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__cast_bit__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(1 AS BIT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (NumberLiteral
      (Number "1"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBit "BIT")))
  (RParen ")"))"#
  );
}
