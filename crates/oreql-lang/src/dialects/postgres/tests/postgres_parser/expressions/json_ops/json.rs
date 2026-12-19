use super::*;

// Note: JSON path operators #> and #>> are skipped here because the token names
// contain sequences that conflict with Rust raw string literal delimiters.

/// JSON field access operator -> - parsed as LambdaExpression with Arrow token
#[test]
fn postgres__json__arrow_field_access__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc -> 'key'",
    r#"(JsonAccessExpression
  (Identifier "doc")
  (Whitespace " ")
  (Arrow "->")
  (StringLiteral
    (Whitespace " ")
    (String "'key'")))"#
  );
}

/// JSON field access as text operator ->>
#[test]
fn postgres__json__double_arrow_field_access__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc ->> 'key'",
    r#"(JsonAccessTextExpression
  (Identifier "doc")
  (Whitespace " ")
  (DArrow "->>")
  (StringLiteral
    (Whitespace " ")
    (String "'key'")))"#
  );
}

/// JSON containment operator @>
#[test]
fn postgres__json__contains__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc @> '{\"key\": \"val\"}'",
    r#"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (AtGt "@>"))
  (StringLiteral
    (Whitespace " ")
    (String "'{\"key\": \"val\"}'")))"#
  );
}

/// JSON contained by operator <@
#[test]
fn postgres__json__contained_by__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc <@ '{\"key\": \"val\"}'",
    r#"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (LtAt "<@"))
  (StringLiteral
    (Whitespace " ")
    (String "'{\"key\": \"val\"}'")))"#
  );
}
