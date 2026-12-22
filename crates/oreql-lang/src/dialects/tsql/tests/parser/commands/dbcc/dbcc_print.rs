use super::*;

#[test]
fn tsql__commands__print__should_parse() {
  assert_tree!(
    TsqlDialect,
    "PRINT 'hello'",
    r#"(PrintStatement
  (KeywordPrint "PRINT")
  (StringLiteral
    (Whitespace " ")
    (String "'hello'")))"#
  );
}

#[test]
fn tsql__commands__dbcc_checkdb__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DBCC CHECKDB ('app_db')",
    r#"(DbccStatement
  (KeywordDbcc "DBCC")
  (Whitespace " ")
  (Identifier "CHECKDB")
  (Whitespace " ")
  (LParen "(")
  (StringLiteral
    (String "'app_db'"))
  (RParen ")"))"#
  );
}
