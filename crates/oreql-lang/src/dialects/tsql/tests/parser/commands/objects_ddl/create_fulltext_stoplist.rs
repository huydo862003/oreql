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

#[test]
fn tsql__commands__objects_ddl__create_fulltext_stoplist__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT STOPLIST empty_stops",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (Identifier "STOPLIST")
  (Whitespace " ")
  (Identifier "empty_stops"))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_fulltext_stoplist__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT STOPLIST inherited FROM mydb.dbo.my_stoplist",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (Identifier "STOPLIST")
  (Whitespace " ")
  (Identifier "inherited")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "my_stoplist")))"#
  );
}
