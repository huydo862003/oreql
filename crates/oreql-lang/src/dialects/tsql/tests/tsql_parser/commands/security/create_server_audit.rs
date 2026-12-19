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
