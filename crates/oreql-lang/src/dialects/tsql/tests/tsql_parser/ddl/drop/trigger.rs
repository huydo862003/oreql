use super::*;

#[test]
fn tsql__drop_trigger__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP TRIGGER mytrigger",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "mytrigger"))"#
  );
}
