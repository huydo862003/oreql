use super::*;

#[test]
fn tsql__transaction__begin_commit__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn tsql__transaction__save__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SAVE TRANSACTION sp1",
    r#"(SavepointStatement
  (KeywordSave "SAVE")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
