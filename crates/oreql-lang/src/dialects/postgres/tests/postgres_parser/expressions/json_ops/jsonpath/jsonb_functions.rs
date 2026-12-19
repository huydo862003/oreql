use super::*;

/// jsonb_path_query function with JSONPath string argument
#[test]
fn postgres__jsonpath__jsonb_path_query__should_parse() {
  assert_expression!(
    PostgresDialect,
    "jsonb_path_query(doc, '$.store.book[*].author')",
    r#"(CallExpression
  (Identifier "jsonb_path_query")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.store.book[*].author'"))
  (RParen ")"))"#
  );
}

/// jsonb_path_exists function
#[test]
fn postgres__jsonpath__path_exists_function__should_parse() {
  assert_expression!(
    PostgresDialect,
    "jsonb_path_exists(doc, '$.key')",
    r#"(CallExpression
  (Identifier "jsonb_path_exists")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.key'"))
  (RParen ")"))"#
  );
}

/// jsonb_path_match function
#[test]
fn postgres__jsonpath__path_match_function__should_parse() {
  assert_expression!(
    PostgresDialect,
    "jsonb_path_match(doc, '$.price > 10')",
    r#"(CallExpression
  (Identifier "jsonb_path_match")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.price > 10'"))
  (RParen ")"))"#
  );
}
