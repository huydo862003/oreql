use super::*;

#[test]
fn tsql__commands__set_ansi_nulls_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET ANSI_NULLS ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordAnsiNulls "ANSI_NULLS")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

#[test]
fn tsql__commands__set_xact_abort_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET XACT_ABORT ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordXactAbort "XACT_ABORT")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}
