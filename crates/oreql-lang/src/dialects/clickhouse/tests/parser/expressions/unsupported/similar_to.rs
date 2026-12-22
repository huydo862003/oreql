use super::*;

/// SIMILAR TO is a PostgreSQL-specific pattern operator - ClickHouse does not support it
/// Since SIMILAR TO is not registered as an infix operator, only the left operand is captured
#[test]
fn clickhouse__expressions__unsupported__similar_to__should_not_parse_as_similar_to_expression() {
  assert_expression!(
    ClickhouseDialect,
    "name SIMILAR TO '%smith%'",
    r#"(Identifier "name")"#
  );
}
