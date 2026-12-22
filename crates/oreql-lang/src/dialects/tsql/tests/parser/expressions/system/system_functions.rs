use super::*;

#[test]
fn tsql__system_variables__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@TRANCOUNT + @@ERROR",
    r#"(BinaryExpression
  (PositionalParameter
    (Parameter "@@TRANCOUNT"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (PositionalParameter
    (Whitespace " ")
    (Parameter "@@ERROR")))"#
  );
}
