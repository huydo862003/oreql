use super::*;

/// ILIKE is not supported in BigQuery: it uses LIKE for pattern matching (case handling via LOWER())
/// Since ILIKE is not registered as a keyword or infix operator, only the left operand is captured
#[test]
fn bigquery__expressions__unsupported__ilike__should_not_parse_as_ilike_expression() {
  assert_expression!(
    BigqueryDialect,
    "name ILIKE '%smith%'",
    r#"(Identifier "name")"#
  );
}
