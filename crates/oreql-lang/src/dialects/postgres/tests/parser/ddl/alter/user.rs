use super::*;

#[test]
fn postgres__alter_user__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__alter_user__with_password__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER USER alice WITH PASSWORD 'secret'",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}

#[test]
fn postgres__alter_user__rename_to__should_parse() {
  assert_tree!(
    PostgresDialect,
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
