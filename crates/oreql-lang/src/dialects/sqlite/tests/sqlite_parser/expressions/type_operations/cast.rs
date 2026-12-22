use super::*;

/// CAST expression with INTEGER data type
#[test]
fn sqlite__cast_as_integer() {
  assert_expression!(
    SqliteDialect,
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
      (KeywordInt "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__cast_as_bigint__should_parse() {
  assert_expression!(
    SqliteDialect,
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
fn sqlite__cast_as_date__should_parse() {
  assert_expression!(
    SqliteDialect,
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
      (Identifier "DATE")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__cast_as_boolean__should_parse() {
  assert_expression!(
    SqliteDialect,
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
