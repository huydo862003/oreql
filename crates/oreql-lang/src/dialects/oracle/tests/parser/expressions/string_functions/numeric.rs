use super::*;

/// TO_NUMBER converts a string or expression to a number
#[test]
fn oracle__string_functions__to_number__should_parse() {
  assert_expression!(
    OracleDialect,
    "TO_NUMBER(val)",
    r#"(CallExpression
  (Identifier "TO_NUMBER")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}
