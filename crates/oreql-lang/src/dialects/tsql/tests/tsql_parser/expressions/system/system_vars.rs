use super::*;

#[test]
fn tsql__expressions__rowcount_var__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@ROWCOUNT",
    r#"(PositionalParameter
  (Parameter "@@ROWCOUNT"))"#
  );
}

#[test]
fn tsql__expressions__identity_var__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@IDENTITY",
    r#"(PositionalParameter
  (Parameter "@@IDENTITY"))"#
  );
}

#[test]
fn tsql__expressions__fetch_status_var__should_parse() {
  assert_expression!(
    TsqlDialect,
    "@@FETCH_STATUS",
    r#"(PositionalParameter
  (Parameter "@@FETCH_STATUS"))"#
  );
}
