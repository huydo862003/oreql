use super::*;

#[test]
fn tsql__commands__create_ddl_trigger__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TRIGGER tr_safety ON DATABASE FOR DROP_TABLE, ALTER_TABLE AS PRINT 'blocked'",
    r#"(CreateTriggerStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_safety")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (KeywordDatabase "DATABASE"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "DROP_TABLE")
  (Comma ",")
  (Whitespace " ")
  (Identifier "ALTER_TABLE")
  (Whitespace " ")
  (KeywordAs "AS")
  (PrintStatement
    (Whitespace " ")
    (KeywordPrint "PRINT")
    (StringLiteral
      (Whitespace " ")
      (String "'blocked'"))))"#
  );
}
