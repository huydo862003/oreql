use super::*;

/// @@VERSION is a TSQL global variable (system parameter)
#[test]
fn tsql__system__version__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@VERSION",
    r#"(PositionalParameter
  (Parameter "@@VERSION"))"#
  );
}
