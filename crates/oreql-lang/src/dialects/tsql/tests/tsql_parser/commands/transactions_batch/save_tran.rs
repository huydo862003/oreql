use super::*;

#[test]
fn tsql__save_transaction__should_parse() {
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
