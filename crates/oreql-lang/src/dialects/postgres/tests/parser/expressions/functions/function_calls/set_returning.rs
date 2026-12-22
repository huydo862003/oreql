use super::*;

/// GENERATE_SERIES function
#[test]
fn postgres__generate_series__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "GENERATE_SERIES(1, 10)",
    r#"(CallExpression
  (Identifier "GENERATE_SERIES")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

/// UNNEST function - UNNEST is a recognized keyword so appears as KeywordUnnest
#[test]
fn postgres__unnest__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "UNNEST(ARRAY[1, 2, 3])",
    r#"(CallExpression
  (KeywordUnnest "UNNEST")
  (LParen "(")
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "3"))
    (RBracket "]"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__set_returning__generate_series_step__should_parse() {
  assert_expression!(
    PostgresDialect,
    "generate_series(1, 100, 10)",
    r#"(CallExpression
  (Identifier "generate_series")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}
