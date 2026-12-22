use super::*;

/// ClickHouse `TUPLE(a, b)` tuple constructor
#[test]
fn clickhouse__expr__tuple__constructor__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "TUPLE(1, 'hello')",
    r#"(CallExpression
  (KeywordTuple "TUPLE")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'hello'"))
  (RParen ")"))"#
  );
}
