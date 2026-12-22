use super::*;

/// ADD PERIOD FOR SYSTEM_TIME - ISO SQL T151 temporal period management
#[test]
fn base__alter_table__add_period_for_system_time__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD PERIOD FOR SYSTEM_TIME (ValidFrom, ValidTo)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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

#[test]
fn base__alter_table__add_period_different_cols__should_parse() {
  assert_tree!(
    "ALTER TABLE contracts ADD PERIOD FOR SYSTEM_TIME (valid_from, valid_to)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "contracts")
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
      (Identifier "valid_from")
      (Comma ",")
      (Whitespace " ")
      (Identifier "valid_to")
      (RParen ")"))))"#
  );
}
