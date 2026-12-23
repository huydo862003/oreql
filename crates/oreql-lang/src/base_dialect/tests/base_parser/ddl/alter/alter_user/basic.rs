use super::*;

#[test]
fn base__alter_user__basic__should_parse() {
  assert_tree!(
    "ALTER USER alice",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn base__alter_user__rename_to__should_parse() {
  assert_tree!(
    "ALTER USER alice RENAME TO bob",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (AlterUserRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "bob")))"#
  );
}
