use super::*;

#[test]
fn tsql__expressions__cast_varchar__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(amount AS VARCHAR(20))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "amount")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "20"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__cast_decimal__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(val AS DECIMAL(10, 2))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "val")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "DECIMAL")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__nested_cast__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CAST(CAST(x AS INT) AS VARCHAR)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (CallExpression
      (KeywordCast "CAST")
      (LParen "(")
      (CastArgumentSpecialForm
        (Identifier "x")
        (Whitespace " ")
        (KeywordAs "AS")
        (DataType
          (Whitespace " ")
          (KeywordInt "INT")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")"))"#
  );
}
