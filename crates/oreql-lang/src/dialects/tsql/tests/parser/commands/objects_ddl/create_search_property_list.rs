use super::*;

#[test]
fn tsql__commands__create_search_property_list__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SEARCH PROPERTY LIST my_props",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSearch "SEARCH")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (Identifier "LIST")
  (Whitespace " ")
  (Identifier "my_props"))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_search_property_list__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SEARCH PROPERTY LIST inherited_props FROM my_other_props",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSearch "SEARCH")
  (Whitespace " ")
  (KeywordProperty "PROPERTY")
  (Whitespace " ")
  (Identifier "LIST")
  (Whitespace " ")
  (Identifier "inherited_props")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_other_props"))"#
  );
}
