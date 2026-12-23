use super::*;

/// ALTER USER IDENTIFIED BY sets the password
#[test]
fn oracle__alter_user__identified_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER USER alice IDENTIFIED BY newpassword",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (AlterUserIdentifiedByClause
    (Whitespace " ")
    (KeywordIdentified "IDENTIFIED")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (Identifier "newpassword")))"#
  );
}

#[test]
fn oracle__alter_user__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER USER alice RENAME TO alice2",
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
    (Identifier "alice2")))"#
  );
}
