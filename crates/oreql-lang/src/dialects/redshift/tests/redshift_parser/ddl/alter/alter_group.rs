use super::*;

#[test]
fn redshift__alter_group__add_user__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER GROUP mygroup ADD USER alice",
    r#"(AlterGroupStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup")
  (AlterGroupAddUserClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn redshift__alter_group__drop_user__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER GROUP mygroup DROP USER alice",
    r#"(AlterGroupStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup")
  (AlterGroupDropUserClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn redshift__alter_group__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER GROUP mygroup RENAME TO newgroup",
    r#"(AlterGroupStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newgroup")))"#
  );
}
