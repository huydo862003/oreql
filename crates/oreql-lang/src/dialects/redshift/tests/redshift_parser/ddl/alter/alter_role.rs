use super::*;

#[test]
fn redshift__alter_role__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER ROLE admin RENAME TO superadmin",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (AlterRoleRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "superadmin")))"#
  );
}

#[test]
fn redshift__alter_role__externalid__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER ROLE admin EXTERNALID 'ext123'",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (Whitespace " ")
  (Identifier "EXTERNALID")
  (Whitespace " ")
  (String "'ext123'"))"#
  );
}
