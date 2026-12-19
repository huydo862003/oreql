use super::*;

/// DROP VIEW removes a view
#[test]
fn sqlite__drop_view() {
  assert_tree!(
    SqliteDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v")))"#
  );
}

/* if exists */

/// DROP VIEW with IF EXISTS
#[test]
fn sqlite__if_exists() {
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
  (TableReference
    (Whitespace " ")
    (Identifier "v")))"#
  );
}
