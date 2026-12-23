use super::*;

#[test]
fn redshift__alter_user__password__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice WITH PASSWORD 'newpass'",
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
  (String "'newpass'"))"#
  );
}

#[test]
fn redshift__alter_user__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__alter_user__createdb__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice CREATEDB",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "CREATEDB"))"#
  );
}

#[test]
fn redshift__alter_user__nocreatedb__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice NOCREATEDB",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "NOCREATEDB"))"#
  );
}

#[test]
fn redshift__alter_user__connection_limit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice CONNECTION LIMIT 10",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordConnection "CONNECTION")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Number "10"))"#
  );
}

#[test]
fn redshift__alter_user__session_timeout__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice SESSION TIMEOUT 300",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "TIMEOUT")
  (Whitespace " ")
  (Number "300"))"#
  );
}

#[test]
fn redshift__alter_user__syslog__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice SYSLOG ACCESS UNRESTRICTED",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "SYSLOG")
  (Whitespace " ")
  (Identifier "ACCESS")
  (Whitespace " ")
  (Identifier "UNRESTRICTED"))"#
  );
}

#[test]
fn redshift__alter_user__externalid__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice EXTERNALID 'ext-id-123'",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "EXTERNALID")
  (Whitespace " ")
  (String "'ext-id-123'"))"#
  );
}

#[test]
fn redshift__alter_user__valid_until__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice VALID UNTIL '2025-01-01'",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "VALID")
  (Whitespace " ")
  (Identifier "UNTIL")
  (Whitespace " ")
  (String "'2025-01-01'"))"#
  );
}

#[test]
fn redshift__alter_user__createuser__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice CREATEUSER",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "CREATEUSER"))"#
  );
}

#[test]
fn redshift__alter_user__nocreateuser__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice NOCREATEUSER",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "NOCREATEUSER"))"#
  );
}

#[test]
fn redshift__alter_user__reset_session_timeout__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER alice RESET SESSION TIMEOUT",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordReset "RESET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "TIMEOUT"))"#
  );
}
