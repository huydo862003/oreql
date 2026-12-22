use super::*;

/// ADD PERIOD FOR SYSTEM_TIME - ISO SQL T151 temporal period management
#[test]
fn postgres__alter_table__add_period_for_system_time__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ADD PERIOD FOR SYSTEM_TIME (ValidFrom, ValidTo)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "PERIOD")
      (DataType))
    (ErrorNode
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (Identifier "SYSTEM_TIME")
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
fn postgres__alter_table__add_period_different_cols__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE contracts ADD PERIOD FOR SYSTEM_TIME (valid_from, valid_to)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "contracts")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "PERIOD")
      (DataType))
    (ErrorNode
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (Identifier "SYSTEM_TIME")
      (Whitespace " ")
      (LParen "(")
      (Identifier "valid_from")
      (Comma ",")
      (Whitespace " ")
      (Identifier "valid_to")
      (RParen ")"))))"#
  );
}
