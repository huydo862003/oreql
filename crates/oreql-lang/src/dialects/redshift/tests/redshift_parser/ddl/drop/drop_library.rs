use super::*;

#[test]
fn redshift__drop_library__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP LIBRARY my_lib",
    r#"(DropLibraryStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordLibrary "LIBRARY")
  (Whitespace " ")
  (Identifier "my_lib"))"#
  );
}

#[test]
fn redshift__drop_library__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP LIBRARY IF EXISTS my_lib",
    r#"(DropLibraryStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordLibrary "LIBRARY")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "my_lib"))"#
  );
}
