use super::*;

#[test]
fn tsql__literal__number__should_parse() {
  assert_expression!(
    TsqlDialect,
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

#[test]
fn tsql__literal__null__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

#[test]
fn tsql__literal__nvarchar_string__should_parse() {
  assert_expression!(
    TsqlDialect,
    "N'hello'",
    "(StringLiteral\n  (String \"N'hello'\"))"
  );
}
