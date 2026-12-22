use super::*;

#[test]
fn base__create_user__basic__should_parse() {
  assert_tree!(
    "CREATE USER alice",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn base__create_user__if_not_exists__should_parse() {
  assert_tree!(
    "CREATE USER IF NOT EXISTS alice",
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
  (Identifier "alice"))"#
  );
}

#[test]
fn base__create_user__other__should_parse() {
  assert_tree!(
    "CREATE USER bob WITH PASSWORD 'secret'",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}
