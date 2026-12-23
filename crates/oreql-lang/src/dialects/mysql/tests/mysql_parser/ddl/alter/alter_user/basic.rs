use super::*;

#[test]
fn mysql__alter_user__rename__should_parse() {
  assert_tree!(
    MysqlDialect,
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

#[test]
fn mysql__alter_user__password__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER USER alice IDENTIFIED BY 'newpass'",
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
    (StringLiteral
      (Whitespace " ")
      (String "'newpass'"))))"#
  );
}

#[test]
fn mysql__alter_user__account_lock__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER USER alice ACCOUNT LOCK",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "ACCOUNT")
  (Whitespace " ")
  (KeywordLock "LOCK"))"#
  );
}

#[test]
fn mysql__alter_user__account_unlock__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER USER alice ACCOUNT UNLOCK",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "ACCOUNT")
  (Whitespace " ")
  (Identifier "UNLOCK"))"#
  );
}

#[test]
fn mysql__alter_user__identified_by__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER USER alice IDENTIFIED BY 'newpassword'",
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
    (StringLiteral
      (Whitespace " ")
      (String "'newpassword'"))))"#
  );
}
