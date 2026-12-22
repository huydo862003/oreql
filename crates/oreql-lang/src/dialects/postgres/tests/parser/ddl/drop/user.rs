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

#[test]
fn postgres__drop_user__multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP USER IF EXISTS u1, u2",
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
  (Identifier "u1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "u2"))"#
  );
}

#[test]
fn postgres__drop_user__single__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP USER myuser",
    r#"(DropUserStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "myuser"))"#
  );
}
