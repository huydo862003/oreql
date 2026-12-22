use super::*;

/// DuckDB list comprehension `[expr FOR x IN list]`
#[test]
fn duckdb__expressions__list_comprehension__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[x * 2 FOR x IN [1, 2, 3]]",
    r#"(ListComprehensionExpression
  (LBracket "[")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Star "*"))
    (NumberLiteral
      (Whitespace " ")
      (Number "2")))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (ArrayExpression
    (Whitespace " ")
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
  (RBracket "]"))"#
  );
}

/// DuckDB nested lambdas: outer lambda references variable from inner lambda
#[test]
fn duckdb__nested_lambdas__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "list_transform(arr, x -> list_filter([4,5,6], y -> y > x))",
    r#"(CallExpression
  (Identifier "list_transform")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (CallExpression
      (Whitespace " ")
      (Identifier "list_filter")
      (LParen "(")
      (ArrayExpression
        (LBracket "[")
        (NumberLiteral
          (Number "4"))
        (Comma ",")
        (NumberLiteral
          (Number "5"))
        (Comma ",")
        (NumberLiteral
          (Number "6"))
        (RBracket "]"))
      (Comma ",")
      (LambdaExpression
        (Whitespace " ")
        (Identifier "y")
        (Whitespace " ")
        (Arrow "->")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "y")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (Whitespace " ")
          (Identifier "x")))
      (RParen ")")))
  (RParen ")"))"#
  );
}
