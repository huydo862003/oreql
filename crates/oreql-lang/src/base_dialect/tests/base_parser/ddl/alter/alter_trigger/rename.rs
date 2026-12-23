use super::*;

#[test]
fn base__alter_trigger__rename__should_parse() {
  assert_tree!(
    "ALTER TRIGGER my_trigger RENAME TO new_trigger",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_trigger")))"#
  );
}
