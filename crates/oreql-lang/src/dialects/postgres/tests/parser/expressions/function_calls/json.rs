use super::*;

/// JSON_VALUE - SQL:2023 T821 JSON path value extraction
#[test]
fn postgres__function_calls__json_value__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_VALUE(doc, '$.name')",
    r#"(CallExpression
  (Identifier "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/// JSON_ARRAYAGG with ORDER BY
#[test]
fn postgres__function_calls__json_arrayagg_order_by__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_ARRAYAGG(x ORDER BY x)",
    r#"(CallExpression
  (Identifier "JSON_ARRAYAGG")
  (LParen "(")
  (Identifier "x")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "x")))
  (RParen ")"))"#
  );
}

/// JSON() value constructor - SQL:2023 T801 JSON type constructor
#[test]
fn postgres__function_calls__json_constructor__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON('{\"a\":1}')",
    r#"(CallExpression
  (KeywordJson "JSON")
  (LParen "(")
  (StringLiteral
    (String "'{\"a\":1}'"))
  (RParen ")"))"#
  );
}
