use super::*;

#[test]
fn oracle__alter_schema__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SCHEMA s RENAME TO s2",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "s2")))"#
  );
}
