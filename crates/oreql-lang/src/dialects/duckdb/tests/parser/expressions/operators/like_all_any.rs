use super::*;

/// LIKE ALL with array: test parse outcome
#[test]
fn duckdb__like_all__array__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a LIKE ALL (ARRAY['%foo%'])",
    r#"(LikeExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LBracket "[")
        (StringLiteral
          (String "'%foo%'"))
        (RBracket "]"))
      (RParen ")"))))"#
  );
}

/// LIKE ANY with array: test parse outcome
#[test]
fn duckdb__like_any__array__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a LIKE ANY (ARRAY['%foo%', '%bar%'])",
    r#"(LikeExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LBracket "[")
        (StringLiteral
          (String "'%foo%'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'%bar%'"))
        (RBracket "]"))
      (RParen ")"))))"#
  );
}
