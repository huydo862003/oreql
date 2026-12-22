use super::*;

#[test]
fn tsql__commands__create_server_audit__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVER AUDIT audit1 TO FILE (FILEPATH = 'C:\\audits\\')",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "audit1")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (Identifier "FILEPATH")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (String "'C:\\audits\\'")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__commands__security__create_server_audit__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVER AUDIT audit2 TO APPLICATION_LOG",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAudit "AUDIT")
  (Whitespace " ")
  (Identifier "audit2")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "APPLICATION_LOG"))"#
  );
}
