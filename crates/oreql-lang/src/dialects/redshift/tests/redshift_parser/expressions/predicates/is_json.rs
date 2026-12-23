use super::*;

#[test]
fn redshift__is_json__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS JSON",
    r#"(IsJsonExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON"))"#
  );
}

#[test]
fn redshift__is_not_json__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS NOT JSON",
    r#"(IsJsonExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordJson "JSON"))"#
  );
}

#[test]
fn redshift__is_json_scalar__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS JSON SCALAR",
    r#"(IsJsonExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordScalar "SCALAR"))"#
  );
}

#[test]
fn redshift__is_json_array__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS JSON ARRAY",
    r#"(IsJsonExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordArray "ARRAY"))"#
  );
}

#[test]
fn redshift__is_json_object__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IS JSON OBJECT",
    r#"(IsJsonExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordObject "OBJECT"))"#
  );
}
