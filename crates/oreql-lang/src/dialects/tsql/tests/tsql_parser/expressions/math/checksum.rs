use super::*;

#[test]
fn tsql__expressions__checksum_star__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CHECKSUM(*)",
    r#"(FunctionCall
  (Identifier "CHECKSUM")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__binary_checksum__should_parse() {
  assert_expression!(
    TsqlDialect,
    "BINARY_CHECKSUM(a, b)",
    r#"(FunctionCall
  (Identifier "BINARY_CHECKSUM")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
