use super::*;

#[test]
fn tsql__commands__backup_database__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BACKUP DATABASE app_db TO DISK = '/var/opt/mssql/backup/app_db.bak'",
    r#"(BackupStatement
  (KeywordBackup "BACKUP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "app_db")
  (Whitespace " ")
  (KeywordTo "TO")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "DISK")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (String "'/var/opt/mssql/backup/app_db.bak'"))))"#
  );
}
