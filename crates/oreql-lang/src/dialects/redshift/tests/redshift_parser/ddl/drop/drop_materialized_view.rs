use super::*;

#[test]
fn redshift__drop_materialized_view__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP MATERIALIZED VIEW mv",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv"))"#
  );
}

#[test]
fn redshift__drop_materialized_view__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP MATERIALIZED VIEW IF EXISTS mv",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mv"))"#
  );
}

#[test]
fn redshift__drop_materialized_view__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP MATERIALIZED VIEW mv CASCADE",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
