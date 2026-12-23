use super::*;

#[test]
fn base__alter_role__basic__should_parse() {
  assert_tree!(
    "ALTER ROLE admin",
    r#"(AlterRoleStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

#[test]
fn base__alter_role__rename_to__should_parse() {
  assert_tree!(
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
