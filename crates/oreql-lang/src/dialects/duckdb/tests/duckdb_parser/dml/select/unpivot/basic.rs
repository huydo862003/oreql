use super::*;

#[test]
fn duckdb__select__unpivot__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UNPIVOT t ON y2020, y2021 INTO NAME year VALUE amount",
    r#"(SelectStatement
  (KeywordUnpivot "UNPIVOT")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "y2020")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y2021")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "NAME")
  (Whitespace " ")
  (Identifier "year")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (Identifier "amount"))"#
  );
}
