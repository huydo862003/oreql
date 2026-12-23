use super::*;

#[test]
fn tsql__commands__create_database_audit_specification__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE DATABASE AUDIT SPECIFICATION db_audit1 FOR SERVER AUDIT audit1 ADD (SELECT ON SCHEMA::dbo BY public)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "SPECIFICATION")
  (Whitespace " ")
  (Identifier "db_audit1")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "audit1")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (LParen "(")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (DColon "::")
  (Identifier "dbo")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (KeywordPublic "public")
  (RParen ")"))"#
  );
}
