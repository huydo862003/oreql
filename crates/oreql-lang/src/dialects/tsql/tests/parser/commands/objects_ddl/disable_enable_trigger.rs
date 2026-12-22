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
  (DotExpression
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
  (Whitespace " ")
  (Identifier "tr_audit")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__disable_enable_trigger__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ENABLE TRIGGER ALL ON dbo.t",
    r#"(EnableStatement
  (KeywordEnable "ENABLE")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
