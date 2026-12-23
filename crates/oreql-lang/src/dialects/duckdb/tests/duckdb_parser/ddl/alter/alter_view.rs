use super::*;

#[test]
fn duckdb__alter_view__rename__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
fn duckdb__alter_view__set_schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
fn duckdb__alter_view__owner_to__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER VIEW v OWNER TO alice",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
