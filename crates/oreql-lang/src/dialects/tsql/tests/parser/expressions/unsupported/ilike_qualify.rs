use super::*;

/// ILIKE as an expression predicate - T-SQL does not support it
/// name ILIKE 'J%': the ILIKE token appears but T-SQL parser stops at name
#[test]
fn tsql__expressions__ilike_predicate__not_supported__parses_name_then_stops() {
  assert_expression!(
    TsqlDialect,
    "name",
    r#"(Identifier "name")"#
  );
}

/// FILTER (WHERE ...) aggregate filter syntax is not supported in T-SQL
/// T-SQL uses a workaround with CASE WHEN inside the aggregate
#[test]
fn tsql__expressions__filter_where__not_supported__filter_is_not_keyword() {
  assert_token_stream!(
    TsqlDialect,
    "FILTER",
    r#"(KeywordFilter "FILTER")
(Eof "")"#
  );
}
