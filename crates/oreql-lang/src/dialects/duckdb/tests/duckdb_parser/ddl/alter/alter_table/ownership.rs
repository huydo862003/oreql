use super::*;

#[test]
fn duckdb__alter_table__owner_to__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t OWNER TO alice",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn duckdb__alter_table__set_schema__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t SET SCHEMA newschema",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}
