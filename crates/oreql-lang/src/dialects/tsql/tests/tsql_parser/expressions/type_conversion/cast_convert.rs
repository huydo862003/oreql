use super::*;

#[test]
fn tsql__expressions__try_cast__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CAST(x AS INT)",
    r#"(TryCastExpression
  (KeywordTryCast "TRY_CAST")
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

#[test]
fn tsql__expressions__convert__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONVERT(VARCHAR(10), d, 120)",
    r#"(FunctionCall
  (Identifier "CONVERT")
  (LParen "(")
  (FunctionCall
    (KeywordVarchar "VARCHAR")
    (LParen "(")
    (NumberLiteral
      (Number "10"))
    (RParen ")"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "d")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "120"))
  (RParen ")"))"#
  );
}
