use super::*;

/// DROP VIEW removes a view
#[test]
fn sqlite__drop_view__basic__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/* if exists */

/// DROP VIEW with IF EXISTS
#[test]
fn sqlite__drop_view__if_exists__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP VIEW IF EXISTS v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v"))"#
  );
}
