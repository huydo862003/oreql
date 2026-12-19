use super::*;

#[test]
fn tsql__expressions__spid__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@SPID",
    r#"(PositionalParameter
  (Parameter "@@SPID"))"#
  );
}

#[test]
fn tsql__expressions__version__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@VERSION",
    r#"(PositionalParameter
  (Parameter "@@VERSION"))"#
  );
}
