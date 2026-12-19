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
  (TableReference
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
