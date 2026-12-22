use super::*;

/// ClickHouse `argMax(val, crit)` aggregate to get value at max criterion
#[test]
fn clickhouse__expr__arg_max__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "argMax(val, dt)",
    r#"(CallExpression
  (Identifier "argMax")
  (LParen "(")
  (Identifier "val")
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}
