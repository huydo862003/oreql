use super::*;

/// DuckDB standalone UNPIVOT statement: UNPIVOT table ON cols INTO NAME col VALUE col
#[test]
fn duckdb__unpivot__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UNPIVOT orders ON jan, feb INTO NAME month VALUE amount",
    r#"(SelectStatement
  (KeywordUnpivot "UNPIVOT")
  (Whitespace " ")
  (Identifier "orders")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "jan")
  (Comma ",")
  (Whitespace " ")
  (Identifier "feb")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "NAME")
  (Whitespace " ")
  (KeywordMonth "month")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (Identifier "amount"))"#
  );
}
