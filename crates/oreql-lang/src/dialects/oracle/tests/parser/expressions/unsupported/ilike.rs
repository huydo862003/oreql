use super::*;

/// Oracle does not support ILIKE: only the left operand is parsed as an expression
#[test]
fn oracle__expressions__unsupported__ilike__should_not_parse_as_ilike_expression() {
  assert_expression!(
    OracleDialect,
    "name ILIKE '%smith%'",
    r#"(Identifier "name")"#
  );
}
