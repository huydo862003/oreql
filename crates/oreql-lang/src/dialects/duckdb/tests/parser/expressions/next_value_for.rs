use super::*;

/// NEXT VALUE FOR sequence - ISO SQL F402
#[test]
fn duckdb__next_value_for__simple__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "NEXT VALUE FOR my_seq",
    r#"(NextValueForExpression
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "my_seq"))"#
  );
}

/// NEXT VALUE FOR qualified sequence - ISO SQL F402
#[test]
fn duckdb__next_value_for__qualified__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "NEXT VALUE FOR schema.my_seq",
    r#"(NextValueForExpression
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (KeywordFor "FOR")
  (DotExpression
    (Whitespace " ")
    (KeywordSchema "schema")
    (Dot ".")
    (Identifier "my_seq")))"#
  );
}

#[test]
fn duckdb__next_value_for__other__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "NEXT VALUE FOR sales.order_seq",
    r#"(NextValueForExpression
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (KeywordFor "FOR")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "order_seq")))"#
  );
}
