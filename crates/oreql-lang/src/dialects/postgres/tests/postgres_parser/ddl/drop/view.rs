use super::*;

/// DROP VIEW basic
#[test]
fn postgres__drop_view__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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

/// DROP VIEW IF EXISTS RESTRICT
#[test]
fn postgres__drop_view__if_exists_restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP VIEW IF EXISTS v RESTRICT",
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
    (Identifier "v"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

/// DROP MATERIALIZED VIEW (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__drop_view__materialized__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP MATERIALIZED VIEW mv",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "mv")))"#
  );
}
