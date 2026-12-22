use super::*;

#[test]
fn tsql__use_database__should_parse() {
  assert_tree!(
    TsqlDialect,
    "USE MyDatabase",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "MyDatabase"))"#
  );
}

#[test]
fn tsql__exec__sp_help__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC sp_help 'table_name'",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (Whitespace " ")
  (Identifier "sp_help")
  (StringLiteral
    (Whitespace " ")
    (String "'table_name'")))"#
  );
}

#[test]
fn tsql__execute__sp_executesql__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXECUTE sp_executesql N'SELECT 1'",
    r#"(ExecStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "sp_executesql")
  (StringLiteral
    (Whitespace " ")
    (NationalString "N'SELECT 1'")))"#
  );
}

#[test]
fn tsql__dbcc__shrinkdatabase__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DBCC SHRINKDATABASE ('MyDatabase', 10)",
    r#"(DbccStatement
  (KeywordDbcc "DBCC")
  (Whitespace " ")
  (Identifier "SHRINKDATABASE")
  (Whitespace " ")
  (LParen "(")
  (StringLiteral
    (String "'MyDatabase'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__set__nocount_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET NOCOUNT ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNocount "NOCOUNT")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

#[test]
fn tsql__print__string_literal__should_parse() {
  assert_tree!(
    TsqlDialect,
    "PRINT 'Hello World'",
    r#"(PrintStatement
  (KeywordPrint "PRINT")
  (StringLiteral
    (Whitespace " ")
    (String "'Hello World'")))"#
  );
}
