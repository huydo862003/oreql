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

#[test]
fn tsql__identity_var__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@IDENTITY",
    r#"(PositionalParameter
  (Parameter "@@IDENTITY"))"#
  );
}

#[test]
fn tsql__fetch_status_var__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@FETCH_STATUS",
    r#"(PositionalParameter
  (Parameter "@@FETCH_STATUS"))"#
  );
}
