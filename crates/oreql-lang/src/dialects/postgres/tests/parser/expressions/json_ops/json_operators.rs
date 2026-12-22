use super::*;

/// #> path extraction
#[test]
fn postgres__json_ops__hash_arrow__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc #> '{a}'",
    r##"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (HashArrow "#>"))
  (StringLiteral
    (Whitespace " ")
    (String "'{a}'")))"##
  );
}

/// #>> path extraction as text
#[test]
fn postgres__json_ops__double_hash_arrow__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc #>> '{a}'",
    r##"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (DHashArrow "#>>"))
  (StringLiteral
    (Whitespace " ")
    (String "'{a}'")))"##
  );
}

/// @@ jsonpath match
#[test]
fn postgres__json_ops__double_at_match__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc @@ '$.price > 10'",
    r#"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (DAt "@@"))
  (StringLiteral
    (Whitespace " ")
    (String "'$.price > 10'")))"#
  );
}

/// ? key exists
#[test]
fn postgres__json_ops__key_exists__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc ? 'key'",
    r#"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (Question "?"))
  (StringLiteral
    (Whitespace " ")
    (String "'key'")))"#
  );
}

/// ?| any key exists
#[test]
fn postgres__json_ops__any_key_exists__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc ?| array['a', 'b']",
    r#"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (QuestionPipe "?|"))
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
    (RBracket "]")))"#
  );
}

/// ?& all keys exist
#[test]
fn postgres__json_ops__all_keys_exist__should_parse() {
  assert_expression!(
    PostgresDialect,
    "doc ?& array['a', 'b']",
    r#"(BinaryExpression
  (Identifier "doc")
  (Operator
    (Whitespace " ")
    (QuestionAmp "?&"))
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
    (RBracket "]")))"#
  );
}
