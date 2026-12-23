use super::*;

#[test]
fn mysql__alter_table__modify_column_positioning__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t MODIFY COLUMN c VARCHAR(100) NOT NULL AFTER a",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterModifyColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")")))
      (NotNullConstraint
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordNull "NULL")))
    (Whitespace " ")
    (KeywordAfter "AFTER")
    (Whitespace " ")
    (Identifier "a")))"#
  );
}
