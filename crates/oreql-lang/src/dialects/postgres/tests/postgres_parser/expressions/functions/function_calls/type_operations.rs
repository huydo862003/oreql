use super::*;

#[test]
fn postgres__cast_as_bigint__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__cast_as_date__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__cast_as_boolean__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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
