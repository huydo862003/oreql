use super::*;

#[test]
fn postgres__drop_materialized_view__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__drop_materialized_view__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP MATERIALIZED VIEW IF EXISTS v CASCADE",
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
  (Identifier "v")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__drop_materialized_view__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP MATERIALIZED VIEW myschema.v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "v")))"#
  );
}
