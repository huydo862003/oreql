use super::*;

#[test]
fn redshift__refresh__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REFRESH MATERIALIZED VIEW mydb.mv",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "mv")))"#
  );
}

#[test]
fn redshift__refresh__with_no_data__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REFRESH MATERIALIZED VIEW mv WITH NO DATA",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordData "DATA")))"#
  );
}

#[test]
fn redshift__refresh__concurrently__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REFRESH MATERIALIZED VIEW mv CONCURRENTLY",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY"))"#
  );
}

#[test]
fn redshift__refresh__user_view__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REFRESH MATERIALIZED VIEW user_summary",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "user_summary"))"#
  );
}
