use super::*;

#[test]
fn tsql__rowcount_var__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@ROWCOUNT",
    r#"(PositionalParameter
  (Parameter "@@ROWCOUNT"))"#
  );
}
