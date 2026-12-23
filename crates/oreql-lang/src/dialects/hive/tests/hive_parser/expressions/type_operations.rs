use super::*;

#[test]
fn hive__cast__to_string__should_parse() {
  assert_expression!(
    HiveDialect,
    "CAST(col AS STRING)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__cast__to_bigint__should_parse() {
  assert_expression!(
    HiveDialect,
    "CAST(amount AS BIGINT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "amount")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__cast__to_double__should_parse() {
  assert_expression!(
    HiveDialect,
    "CAST(val AS DOUBLE)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "val")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__cast__to_decimal__should_parse() {
  assert_expression!(
    HiveDialect,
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

#[test]
fn hive__nested_cast__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "CAST(CAST(x AS INT) AS VARCHAR(100))",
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
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn hive__coalesce_multi__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "COALESCE(a, b, c, 0)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
