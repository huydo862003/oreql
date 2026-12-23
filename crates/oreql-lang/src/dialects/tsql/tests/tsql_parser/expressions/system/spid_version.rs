use super::*;

#[test]
fn tsql__spid__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@SPID",
    r#"(PositionalParameter
  (Parameter "@@SPID"))"#
  );
}

#[test]
fn tsql__version__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@VERSION",
    r#"(PositionalParameter
  (Parameter "@@VERSION"))"#
  );
}
