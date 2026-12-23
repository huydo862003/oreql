use super::*;

#[test]
fn duckdb__alter_user__rename__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER USER alice RENAME TO bob",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (AlterUserRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "bob")))"#
  );
}

#[test]
fn duckdb__alter_user__password__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER USER alice WITH PASSWORD 'secret'",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}
