use super::*;

/// Type cast `::` operator produces TypeCastExpression with DataType on the right
#[test]
fn redshift__type_cast__type_cast_operator__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "x::INT",
    r#"(TypeCastExpression
  (Identifier "x")
  (DColon "::")
  (DataType
    (KeywordInt "INT")))"#
  );
}

/// Lambda expression
#[test]
fn redshift__type_cast__lambda_expression__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "x -> x + 1",
    r#"(Identifier "x")"#
  );
}

#[test]
fn redshift__type_cast__other__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAST(price AS DECIMAL(10, 2))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "price")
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
