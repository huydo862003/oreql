use super::*;

#[test]
fn tsql__alter_table__add_period_for_system_time__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t ADD PERIOD FOR SYSTEM_TIME (ValidFrom, ValidTo)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (PeriodForSystemTimeClause
    (Whitespace " ")
    (KeywordPeriod "PERIOD")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordSystemTime "SYSTEM_TIME")
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "ValidFrom"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "ValidTo"))
    (RParen ")")))"#
  );
}
