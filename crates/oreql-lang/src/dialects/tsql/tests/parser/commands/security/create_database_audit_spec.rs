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

#[test]
fn tsql__commands__security__create_database_audit_spec__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE DATABASE AUDIT SPECIFICATION db_audit2 FOR SERVER AUDIT audit2 ADD (INSERT ON dbo.t BY public)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "SPECIFICATION")
  (Whitespace " ")
  (Identifier "db_audit2")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "audit2")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (LParen "(")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (KeywordPublic "public")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__commands__security__create_database_audit_spec__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE DATABASE AUDIT SPECIFICATION db_audit3 FOR SERVER AUDIT audit3 ADD (DELETE ON dbo.orders BY dbo)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "SPECIFICATION")
  (Whitespace " ")
  (Identifier "db_audit3")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "audit3")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (LParen "(")
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "orders"))
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Identifier "dbo")
  (RParen ")"))"#
  );
}
