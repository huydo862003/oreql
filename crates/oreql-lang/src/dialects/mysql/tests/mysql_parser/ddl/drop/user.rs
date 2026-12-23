use super::*;

#[test]
fn mysql__drop_user__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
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
