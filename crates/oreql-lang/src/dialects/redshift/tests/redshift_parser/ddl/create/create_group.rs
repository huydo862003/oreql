use super::*;

#[test]
fn redshift__create_group__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE GROUP mygroup",
    r#"(CreateGroupStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup"))"#
  );
}

#[test]
fn redshift__create_group__with_user__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE GROUP mygroup WITH USER alice, bob",
    r#"(CreateGroupStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Comma ",")
  (Whitespace " ")
  (Identifier "bob"))"#
  );
}
