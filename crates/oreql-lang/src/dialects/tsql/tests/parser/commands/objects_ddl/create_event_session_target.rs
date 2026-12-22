use super::*;

#[test]
fn tsql__commands__create_event_session_with_target__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EVENT SESSION xe1 ON SERVER ADD EVENT sqlserver.rpc_completed ADD TARGET package0.ring_buffer",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "xe1")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (DotExpression
    (Whitespace " ")
    (Identifier "sqlserver")
    (Dot ".")
    (Identifier "rpc_completed"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordTarget "TARGET")
  (DotExpression
    (Whitespace " ")
    (Identifier "package0")
    (Dot ".")
    (Identifier "ring_buffer")))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_event_session_target__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EVENT SESSION xe3 ON SERVER ADD EVENT sqlserver.login ADD TARGET package0.event_file (SET filename = N'login.xel')",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "xe3")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (DotExpression
    (Whitespace " ")
    (Identifier "sqlserver")
    (Dot ".")
    (KeywordLogin "login"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordTarget "TARGET")
  (DotExpression
    (Whitespace " ")
    (Identifier "package0")
    (Dot ".")
    (Identifier "event_file"))
  (Whitespace " ")
  (LParen "(")
  (KeywordSet "SET")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "filename")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (NationalString "N'login.xel'")))
  (RParen ")"))"#
  );
}
