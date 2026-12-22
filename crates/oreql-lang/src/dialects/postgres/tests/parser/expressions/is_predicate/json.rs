use super::*;

/// IS JSON predicate (SQL:2023 T821)
#[test]
fn postgres__is_predicate__is_json__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__is_predicate__is_not_json__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__is_predicate__is_json_value__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// IS JSON WITH UNIQUE KEYS predicate (SQL:2023 T826)
#[test]
fn postgres__is_predicate__is_json_with_unique_keys__should_parse() {
  assert_expression!(
    PostgresDialect,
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
  (KeywordUnique "UNIQUE"))"#
  );
}

/// IS JSON OBJECT WITH UNIQUE KEYS: type qualifier followed by uniqueness constraint (SQL:2023 T826)
#[test]
fn postgres__is_predicate__is_json_object_with_unique_keys__should_parse() {
  assert_expression!(
    PostgresDialect,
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
  (KeywordUnique "UNIQUE"))"#
  );
}
