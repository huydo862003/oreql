use super::*;

/// IS JSON predicate (SQL:2023 T821)
#[test]
fn base__is_predicate__is_json__should_parse() {
  assert_expression!(
    "col IS JSON",
    r#"(IsJsonExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON"))"#
  );
}

/// IS NOT JSON predicate
#[test]
fn base__is_predicate__is_not_json__should_parse() {
  assert_expression!(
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

/// IS JSON VALUE predicate (SQL:2023 T822)
#[test]
fn base__is_predicate__is_json_value__should_parse() {
  assert_expression!(
    "doc IS JSON VALUE",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordValue "VALUE"))"#
  );
}

/// IS JSON ARRAY predicate (SQL:2023 T823)
#[test]
fn base__is_predicate__is_json_array__should_parse() {
  assert_expression!(
    "doc IS JSON ARRAY",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordArray "ARRAY"))"#
  );
}

/// IS JSON OBJECT predicate (SQL:2023 T824)
#[test]
fn base__is_predicate__is_json_object__should_parse() {
  assert_expression!(
    "doc IS JSON OBJECT",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordObject "OBJECT"))"#
  );
}

/// IS JSON SCALAR predicate (SQL:2023 T825)
#[test]
fn base__is_predicate__is_json_scalar__should_parse() {
  assert_expression!(
    "doc IS JSON SCALAR",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordScalar "SCALAR"))"#
  );
}

/// IS NOT JSON SCALAR predicate
#[test]
fn base__is_predicate__is_not_json_scalar__should_parse() {
  assert_expression!(
    "doc IS NOT JSON SCALAR",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordScalar "SCALAR"))"#
  );
}

/// IS JSON WITH UNIQUE KEYS predicate (SQL:2023 T826)
#[test]
fn base__is_predicate__is_json_with_unique_keys__should_parse() {
  assert_expression!(
    "doc IS JSON WITH UNIQUE KEYS",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordKeys "KEYS"))"#
  );
}

/// IS JSON OBJECT WITH UNIQUE KEYS - type qualifier followed by uniqueness constraint (SQL:2023 T826)
#[test]
fn base__is_predicate__is_json_object_with_unique_keys__should_parse() {
  assert_expression!(
    "doc IS JSON OBJECT WITH UNIQUE KEYS",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordObject "OBJECT")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordKeys "KEYS"))"#
  );
}

/// IS JSON VALUE WITH UNIQUE KEYS - scalar value with unique constraint (SQL:2023 T826)
#[test]
fn base__is_predicate__is_json_value_with_unique_keys__should_parse() {
  assert_expression!(
    "doc IS JSON VALUE WITH UNIQUE KEYS",
    r#"(IsJsonExpression
  (Identifier "doc")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordKeys "KEYS"))"#
  );
}
