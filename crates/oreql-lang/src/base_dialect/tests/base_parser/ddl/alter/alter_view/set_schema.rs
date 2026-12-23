use super::*;

/// ALTER VIEW OWNER TO - ownership transfer
#[test]
fn base__alter_view__owner_to__should_parse() {
  assert_tree!(
    "ALTER VIEW myview OWNER TO alice",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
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
fn base__alter_view__set_schema__should_parse() {
  assert_tree!(
    "ALTER VIEW myview SET SCHEMA newschema",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}
