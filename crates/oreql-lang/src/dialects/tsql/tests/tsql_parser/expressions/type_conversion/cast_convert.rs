use super::*;

#[test]
fn tsql__try_cast__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CAST(x AS INT)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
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

#[test]
fn tsql__convert__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONVERT(VARCHAR(10), d, 120)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (CallExpression
      (KeywordVarchar "VARCHAR")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")"))
    (Comma ",")
    (DataType
      (Whitespace " ")
      (Identifier "d"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "120")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__cast__as_bigint__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(x AS BIGINT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__cast__as_date__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(x AS DATE)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__cast__as_boolean__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(x AS BOOLEAN)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}
