use super::*;

/// Trino ROW(field T, ...) named struct type in CAST
#[test]
fn trino__type_cast__row_named_struct__should_parse() {
  assert_expression!(
    TrinoDialect,
    "CAST(x AS ROW(name VARCHAR, age INT))",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordRow "ROW")
      (DataTypeParameter
        (LParen "(")
        (ColumnDefinition
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordVarchar "VARCHAR")))
        (Comma ",")
        (ColumnDefinition
          (Whitespace " ")
          (Identifier "age")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
/// Trino FUNCTION(T, ...) -> R function type in CAST
#[test]
fn trino__type_cast__function_type__should_parse() {
  assert_expression!(
    TrinoDialect,
    "CAST(f AS FUNCTION(INT, INT) -> BOOLEAN)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "f")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordFunction "FUNCTION")
      (DataTypeParameter
        (LParen "(")
        (KeywordInt "INT")
        (Comma ",")
        (Whitespace " ")
        (KeywordInt "INT")
        (RParen ")"))
      (Whitespace " ")
      (Arrow "->")
      (DataType
        (Whitespace " ")
        (KeywordBoolean "BOOLEAN"))))
  (RParen ")"))"#
  );
}

/// Trino FUNCTION(T) -> R zero-arg function type
#[test]
fn trino__type_cast__function_type_zero_args__should_parse() {
  assert_expression!(
    TrinoDialect,
    "CAST(f AS FUNCTION() -> VARCHAR)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "f")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordFunction "FUNCTION")
      (DataTypeParameter
        (LParen "(")
        (RParen ")"))
      (Whitespace " ")
      (Arrow "->")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR"))))
  (RParen ")"))"#
  );
}
