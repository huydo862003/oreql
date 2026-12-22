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

#[test]
fn tsql__commands__objects_ddl__create_fulltext_catalog__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT CATALOG prod_catalog",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (KeywordCatalog "CATALOG")
  (Whitespace " ")
  (Identifier "prod_catalog"))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_fulltext_catalog__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FULLTEXT CATALOG hr_catalog WITH ACCENT_SENSITIVITY = ON",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFulltext "FULLTEXT")
  (Whitespace " ")
  (KeywordCatalog "CATALOG")
  (Whitespace " ")
  (Identifier "hr_catalog")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ACCENT_SENSITIVITY")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))))"#
  );
}
