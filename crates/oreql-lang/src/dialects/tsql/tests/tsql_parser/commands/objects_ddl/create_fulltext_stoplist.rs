use super::*;

#[test]
fn tsql__commands__create_fulltext_stoplist__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT STOPLIST my_stoplist FROM SYSTEM STOPLIST",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (Identifier "STOPLIST")
  (Whitespace " ")
  (Identifier "my_stoplist")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordSystem "SYSTEM")
  (Whitespace " ")
  (Identifier "STOPLIST"))"#
  );
}
