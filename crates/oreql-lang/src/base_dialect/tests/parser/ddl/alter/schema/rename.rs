use super::*;

/// ALTER SCHEMA OWNER TO: ownership transfer
#[test]
fn base__alter_schema__owner_to__should_parse() {
  assert_tree!(
    "ALTER SCHEMA myschema OWNER TO alice",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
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
fn base__alter_schema__rename__should_parse() {
  assert_tree!(
    "ALTER SCHEMA myschema RENAME TO newschema",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}

#[test]
fn base__alter_schema__rename_other__should_parse() {
  assert_tree!(
    "ALTER SCHEMA private RENAME TO internal",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private")
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "internal"))"#
  );
}
