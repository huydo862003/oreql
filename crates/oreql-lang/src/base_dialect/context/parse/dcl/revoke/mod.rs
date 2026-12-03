//! REVOKE parsing is implemented in the GRANT module since they share structure

#[cfg(test)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn revoke_select_insert() {
    assert_tree!(
      "REVOKE SELECT, INSERT ON t FROM user1",
      r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Comma ",")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "user1"))"#
    );
  }

  #[test]
  fn revoke_insert() {
    assert_tree!(
      "REVOKE INSERT ON t FROM user1",
      r#"(RevokeStatement
  (KeywordRevoke "REVOKE")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "user1"))"#
    );
  }
}
