use super::*;

/// ALTER TYPE SET SCHEMA - move to another schema
#[test]
fn base__alter_type__set_schema__should_parse() {
  assert_tree!(
    "ALTER TYPE mytype SET SCHEMA myschema",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mytype")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

/// ALTER TYPE OWNER TO - ownership transfer
#[test]
fn base__alter_type__owner_to__should_parse() {
  assert_tree!(
    "ALTER TYPE mytype OWNER TO alice",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mytype")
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
fn base__alter_type__rename__should_parse() {
  assert_tree!(
    "ALTER TYPE mytype RENAME TO newtype",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mytype")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newtype")))"#
  );
}
