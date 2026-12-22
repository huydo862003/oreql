use super::*;

/// JSON_SERIALIZE converts a value to a JSON string
#[test]
fn redshift__json_misc__json_serialize__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_SERIALIZE(col)",
    r#"(CallExpression
  (Identifier "JSON_SERIALIZE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// IS_VALID_JSON checks whether a string is valid JSON
#[test]
fn redshift__json_misc__is_valid_json__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IS_VALID_JSON(col)",
    r#"(CallExpression
  (Identifier "IS_VALID_JSON")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
