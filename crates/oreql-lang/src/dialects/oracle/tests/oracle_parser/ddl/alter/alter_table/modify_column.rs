use super::*;

#[test]
fn oracle__alter_table__modify_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t MODIFY (a VARCHAR2(100) NOT NULL)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordModify "MODIFY")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordA "a")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR2")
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
  (RParen ")"))"#
  );
}

#[test]
fn oracle__alter_table__enable_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ENABLE CONSTRAINT fk_t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordEnable "ENABLE")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (ConstraintName
    (Whitespace " ")
    (Identifier "fk_t")))"#
  );
}
