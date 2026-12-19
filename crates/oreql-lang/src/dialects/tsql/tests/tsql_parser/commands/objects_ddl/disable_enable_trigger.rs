use super::*;

#[test]
fn tsql__commands__disable_trigger_all__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DISABLE TRIGGER ALL ON dbo.t",
    r#"(DisableStatement
  (KeywordDisable "DISABLE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn tsql__commands__enable_trigger__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ENABLE TRIGGER tr_audit ON dbo.t",
    r#"(EnableStatement
  (KeywordEnable "ENABLE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (TableReference
    (Whitespace " ")
    (Identifier "tr_audit"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
