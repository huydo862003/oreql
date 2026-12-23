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
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (AlterTableAddPeriodClause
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
      (Identifier "ValidFrom")
      (Comma ",")
      (Whitespace " ")
      (Identifier "ValidTo")
      (RParen ")"))))"#
  );
}
