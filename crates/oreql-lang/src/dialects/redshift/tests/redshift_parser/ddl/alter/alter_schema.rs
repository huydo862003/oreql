use super::*;

#[test]
fn redshift__alter_schema__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__alter_schema__owner_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__alter_schema__quota__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER SCHEMA myschema QUOTA 100 GB",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (QuotaProperty
    (Whitespace " ")
    (KeywordQuota "QUOTA")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))
    (Whitespace " ")
    (Identifier "GB")))"#
  );
}
