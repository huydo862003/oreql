use super::*;

/// Trino CAST(expr AS type) standard form
#[test]
fn trino__type_cast__cast_to_integer__should_parse() {
  assert_expression!(
    TrinoDialect,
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
