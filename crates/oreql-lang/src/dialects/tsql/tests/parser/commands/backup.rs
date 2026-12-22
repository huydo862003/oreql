use super::*;

#[test]
fn tsql__commands__backup__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BACKUP DATABASE mydb TO DISK = '/backup/mydb.bak'",
    r#"(BackupStatement
  (KeywordBackup "BACKUP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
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
      (String "'/backup/mydb.bak'"))))"#
  );
}

#[test]
fn tsql__commands__backup__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BACKUP LOG mydb TO DISK = '/backup/mydb_log.bak'",
    r#"(BackupStatement
  (KeywordBackup "BACKUP")
  (Whitespace " ")
  (Identifier "LOG")
  (Whitespace " ")
  (Identifier "mydb")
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
      (String "'/backup/mydb_log.bak'"))))"#
  );
}
