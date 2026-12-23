//! REVOKE parsing is implemented in the GRANT module since they share structure

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn revoke_select_insert__should_parse() {
    assert_tree!(
      "REVOKE SELECT, INSERT ON t FROM user1",
      r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT"))
    (Comma ",")
    (Privilege
      (Whitespace " ")
      (KeywordInsert "INSERT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
    );
  }

  #[test]
  fn revoke_insert__should_parse() {
    assert_tree!(
      "REVOKE INSERT ON t FROM user1",
      r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordInsert "INSERT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
    );
  }
}
