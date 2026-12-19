use super::*;

#[test]
fn tsql__expressions__convert_iso8601__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONVERT(NVARCHAR(30), GETDATE(), 126)",
    r#"(FunctionCall
  (Identifier "CONVERT")
  (LParen "(")
  (FunctionCall
    (KeywordNvarchar "NVARCHAR")
    (LParen "(")
    (NumberLiteral
      (Number "30"))
    (RParen ")"))
  (Comma ",")
  (FunctionCall
    (Whitespace " ")
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "126"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__try_cast_datetime2__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CAST('2026-12-17' AS DATETIME2)",
    r#"(TryCastExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (StringLiteral
    (String "'2026-12-17'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (Identifier "DATETIME2"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__cast_bit__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(1 AS BIT)",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordBit "BIT"))
  (RParen ")"))"#
  );
}
