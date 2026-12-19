use super::*;

#[test]
fn base__show__with_tables_from_like__should_parse() {
  assert_tree!(
    "SHOW FULL TABLES FROM mydb LIKE 'user%'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (Identifier "TABLES")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "mydb")))
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'user%'")))"#
  );
}

#[test]
fn base__show__with_create_table__should_parse() {
  assert_tree!(
    "SHOW CREATE TABLE users",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}

#[test]
fn base__show__with_table_status__should_parse() {
  assert_tree!(
    "SHOW TABLE STATUS FROM mydb",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "STATUS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "mydb"))))"#
  );
}
