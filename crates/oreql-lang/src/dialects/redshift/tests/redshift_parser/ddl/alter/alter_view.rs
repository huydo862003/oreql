use super::*;

#[test]
fn redshift__alter_view__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER VIEW myview RENAME TO newview",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newview")))"#
  );
}

#[test]
fn redshift__alter_view__set_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER VIEW v SET SCHEMA newschema",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}

#[test]
fn redshift__alter_view__rebuild__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER VIEW mv REBUILD",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordRebuild "REBUILD"))"#
  );
}

#[test]
fn redshift__alter_materialized_view__auto_refresh_yes__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER MATERIALIZED VIEW mv AUTO REFRESH YES",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordAuto "AUTO")
  (Whitespace " ")
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (Identifier "YES"))"#
  );
}

#[test]
fn redshift__alter_materialized_view__auto_refresh_no__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER MATERIALIZED VIEW mv AUTO REFRESH NO",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordAuto "AUTO")
  (Whitespace " ")
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordNo "NO"))"#
  );
}

#[test]
fn redshift__alter_materialized_view__rebuild__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER MATERIALIZED VIEW mv REBUILD",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordRebuild "REBUILD"))"#
  );
}
