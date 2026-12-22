use super::*;

/// Postgres `ARRAY @> ARRAY` containment operator
#[test]
fn postgres__array_contains__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY[1,2,3] @> ARRAY[1]",
    r#"(BinaryExpression
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Number "2"))
    (Comma ",")
    (NumberLiteral
      (Number "3"))
    (RBracket "]"))
  (Operator
    (Whitespace " ")
    (AtGt "@>"))
  (ArrayExpression
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (RBracket "]")))"#
  );
}
