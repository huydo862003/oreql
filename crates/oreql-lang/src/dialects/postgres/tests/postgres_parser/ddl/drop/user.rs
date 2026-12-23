use super::*;

#[test]
fn postgres__drop_user__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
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
