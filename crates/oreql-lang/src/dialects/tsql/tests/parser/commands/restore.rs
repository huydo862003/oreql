use super::*;

#[test]
fn tsql__commands__restore__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "RESTORE DATABASE app_db FROM DISK = '/var/opt/mssql/backup/app_db.bak2' WITH REPLACE, RECOVERY",
    r#"(RestoreStatement
  (KeywordRestore "RESTORE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "app_db")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "DISK")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (String "'/var/opt/mssql/backup/app_db.bak2'")))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordReplace "REPLACE")
    (Comma ",")
    (Whitespace " ")
    (Identifier "RECOVERY")))"#
  );
}
