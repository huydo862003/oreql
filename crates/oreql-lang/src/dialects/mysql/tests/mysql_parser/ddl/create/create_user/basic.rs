use super::*;

#[test]
fn mysql__create_user__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE USER alice IDENTIFIED BY 'password'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (AlterUserIdentifiedByClause
    (Whitespace " ")
    (KeywordIdentified "IDENTIFIED")
    (Whitespace " ")
    (KeywordBy "BY")
    (StringLiteral
      (Whitespace " ")
      (String "'password'"))))"#
  );
}

#[test]
fn mysql__create_user__if_not_exists__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE USER IF NOT EXISTS alice IDENTIFIED BY 'password'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "alice")
  (AlterUserIdentifiedByClause
    (Whitespace " ")
    (KeywordIdentified "IDENTIFIED")
    (Whitespace " ")
    (KeywordBy "BY")
    (StringLiteral
      (Whitespace " ")
      (String "'password'"))))"#
  );
}
