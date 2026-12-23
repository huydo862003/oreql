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
