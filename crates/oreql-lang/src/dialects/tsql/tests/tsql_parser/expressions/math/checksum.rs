use super::*;

#[test]
fn tsql__checksum_star__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CHECKSUM(*)",
    r#"(CallExpression
  (Identifier "CHECKSUM")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__binary_checksum__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "BINARY_CHECKSUM(a, b)",
    r#"(CallExpression
  (Identifier "BINARY_CHECKSUM")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
