use super::*;

#[test]
fn tsql__commands__create_fulltext_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT INDEX ON dbo.docs(body) KEY INDEX pk_docs",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "docs"))
  (LParen "(")
  (Identifier "body")
  (RParen ")")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "pk_docs"))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_fulltext_index__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT INDEX ON dbo.articles(content) KEY INDEX pk_articles ON ftcat",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "articles"))
  (LParen "(")
  (Identifier "content")
  (RParen ")")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "pk_articles")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "ftcat"))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_fulltext_index__schema_qualified__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT INDEX ON dbo.articles(title, content) KEY INDEX pk_articles WITH STOPLIST = SYSTEM",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "articles"))
  (LParen "(")
  (Identifier "title")
  (Comma ",")
  (Whitespace " ")
  (Identifier "content")
  (RParen ")")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "pk_articles")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "STOPLIST")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordSystem "SYSTEM"))))"#
  );
}
