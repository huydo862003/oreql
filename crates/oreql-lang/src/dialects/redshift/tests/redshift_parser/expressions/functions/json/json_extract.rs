use super::*;

#[test]
fn redshift__json_extract_path_text__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_EXTRACT_PATH_TEXT(col, 'key')",
    r#"(CallExpression
  (Identifier "JSON_EXTRACT_PATH_TEXT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'key'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__json_array_length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_ARRAY_LENGTH(col)",
    r#"(CallExpression
  (Identifier "JSON_ARRAY_LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__json_extract_array_element_text__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_EXTRACT_ARRAY_ELEMENT_TEXT('[1,2,3]', 0)",
    r#"(CallExpression
  (Identifier "JSON_EXTRACT_ARRAY_ELEMENT_TEXT")
  (LParen "(")
  (StringLiteral
    (String "'[1,2,3]'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__json_array_element_text__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_ARRAY_ELEMENT_TEXT('[\"a\",\"b\"]', 1)",
    r#"(CallExpression
  (Identifier "JSON_ARRAY_ELEMENT_TEXT")
  (LParen "(")
  (StringLiteral
    (String "'[\"a\",\"b\"]'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__json_object_keys__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_OBJECT_KEYS(col)",
    r#"(CallExpression
  (Identifier "JSON_OBJECT_KEYS")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
