use super::*;

/// CAST to INT
#[test]
fn mysql__cast__int__should_parse() {
  assert_expression!(
    MysqlDialect,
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

/// CAST to VARCHAR with length
#[test]
fn mysql__cast__varchar_with_length__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CAST(y AS VARCHAR(255))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "y")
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

#[test]
fn mysql__expression__convert_using__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONVERT(x USING utf8)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "utf8"))
  (RParen ")"))"#
  );
}
