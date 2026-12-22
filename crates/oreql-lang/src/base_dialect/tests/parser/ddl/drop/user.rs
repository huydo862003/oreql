use super::*;

#[test]
fn base__drop_user__basic__should_parse() {
  assert_tree!(
    "DROP USER alice",
    r#"(DropUserStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn base__drop_user__if_exists__should_parse() {
  assert_tree!(
    "DROP USER IF EXISTS alice",
    r#"(DropUserStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordUser "USER")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn base__drop_user__cascade__should_parse() {
  assert_tree!(
    "DROP USER IF EXISTS bob",
    r#"(DropUserStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordUser "USER")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "bob"))"#
  );
}
