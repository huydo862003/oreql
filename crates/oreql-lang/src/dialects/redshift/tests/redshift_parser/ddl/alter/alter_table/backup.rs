use super::*;

#[test]
fn redshift__alter_table__backup_no__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t BACKUP NO",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableBackupClause
    (Whitespace " ")
    (KeywordBackup "BACKUP")
    (Whitespace " ")
    (KeywordNo "NO")))"#
  );
}

#[test]
fn redshift__alter_table__backup_yes__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t BACKUP YES",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableBackupClause
    (Whitespace " ")
    (KeywordBackup "BACKUP")
    (Whitespace " ")
    (Identifier "YES")))"#
  );
}
