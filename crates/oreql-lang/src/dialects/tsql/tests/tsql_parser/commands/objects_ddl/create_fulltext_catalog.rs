use super::*;

#[test]
fn tsql__commands__create_fulltext_catalog__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT CATALOG ft_cat AS DEFAULT",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (KeywordCatalog "CATALOG")
  (Whitespace " ")
  (Identifier "ft_cat")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordDefault "DEFAULT"))"#
  );
}
