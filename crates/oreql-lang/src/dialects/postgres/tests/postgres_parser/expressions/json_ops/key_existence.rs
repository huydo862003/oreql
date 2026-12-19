use super::*;

/// jsonb_exists function (function form of ? operator)
#[test]
fn postgres__json__jsonb_exists__should_parse() {
  assert_expression!(
    PostgresDialect,
    "jsonb_exists(doc, 'key')",
    r#"(CallExpression
  (Identifier "jsonb_exists")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'key'"))
  (RParen ")"))"#
  );
}

/// jsonb_exists_any function (function form of ?| operator)
#[test]
fn postgres__json__jsonb_exists_any__should_parse() {
  assert_expression!(
    PostgresDialect,
    "jsonb_exists_any(doc, array['a', 'b'])",
    r#"(CallExpression
  (Identifier "jsonb_exists_any")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (ArrayExpression
    (Whitespace " ")
    (KeywordArray "array")
    (LBracket "[")
    (StringLiteral
      (String "'a'"))
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "'b'"))
    (RBracket "]"))
  (RParen ")"))"#
  );
}
