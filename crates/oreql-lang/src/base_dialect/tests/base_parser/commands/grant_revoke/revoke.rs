use super::*;

#[test]
fn base__revoke__select_on_table__should_parse() {
  assert_tree!(
    "REVOKE SELECT ON TABLE t FROM guest CASCADE",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "guest")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn base__revoke__grant_option_for__should_parse() {
  assert_tree!(
    "REVOKE GRANT OPTION FOR SELECT ON SCHEMA s FROM user1 CASCADE",
    r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordOption "OPTION")
  (Whitespace " ")
  (KeywordFor "FOR")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (SchemaReference
      (Whitespace " ")
      (Identifier "s")))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1")))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
