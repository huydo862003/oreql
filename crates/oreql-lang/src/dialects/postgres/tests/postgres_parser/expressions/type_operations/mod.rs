use super::*;

mod cast;
mod collate;
mod typecast;

#[test]
fn postgres__nested_cast__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__coalesce_multi__should_parse() {
  assert_expression!(
    PostgresDialect,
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
