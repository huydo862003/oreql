use super::*;

/// COUNT(*) aggregate function
#[test]
fn postgres__function_calls__count_star__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COUNT(*)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

/// SUM aggregate function
#[test]
fn postgres__function_calls__sum__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SUM(a)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (Identifier "a")
  (RParen ")"))"#
  );
}
