use super::*;

#[test]
fn base__drop_trigger__should_parse() {
  assert_tree!(
    "DROP TRIGGER trg",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (TableReference
    (Whitespace " ")
    (Identifier "trg")))"#
  );
}
