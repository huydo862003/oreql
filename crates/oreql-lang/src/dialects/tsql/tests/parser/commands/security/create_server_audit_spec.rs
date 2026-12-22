use super::*;

#[test]
fn tsql__commands__create_server_audit_specification__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVER AUDIT SPECIFICATION srv_audit1 FOR SERVER AUDIT audit1 ADD (FAILED_LOGIN_GROUP)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "SPECIFICATION")
  (Whitespace " ")
  (Identifier "srv_audit1")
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
  (Identifier "FAILED_LOGIN_GROUP")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__commands__security__create_server_audit_spec__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVER AUDIT SPECIFICATION srv_audit3 FOR SERVER AUDIT audit3 ADD (DATABASE_CHANGE_GROUP, LOGIN_CHANGE_PASSWORD_GROUP)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "SPECIFICATION")
  (Whitespace " ")
  (Identifier "srv_audit3")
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
  (Identifier "DATABASE_CHANGE_GROUP")
  (Comma ",")
  (Whitespace " ")
  (Identifier "LOGIN_CHANGE_PASSWORD_GROUP")
  (RParen ")"))"#
  );
}
