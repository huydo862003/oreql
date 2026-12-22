use super::*;

/// DuckDB standalone PIVOT statement: PIVOT table ON col USING agg
#[test]
fn duckdb__pivot__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "PIVOT orders ON status USING sum(amount)",
    r#"(SelectStatement
  (KeywordPivot "PIVOT")
  (Whitespace " ")
  (Identifier "orders")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "status")
  (Whitespace " ")
  (KeywordUsing "USING")
  (CallExpression
    (Whitespace " ")
    (Identifier "sum")
    (LParen "(")
    (Identifier "amount")
    (RParen ")")))"#
  );
}
