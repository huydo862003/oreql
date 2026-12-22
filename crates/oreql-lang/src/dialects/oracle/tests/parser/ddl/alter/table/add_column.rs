use super::*;

#[test]
fn oracle__alter_table__add_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ADD col INTEGER",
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
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}

/// Oracle ALTER TABLE ADD (col type) - Oracle-style with parentheses
#[test]
fn oracle__alter_table__add_column_parens__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ADD (col2 VARCHAR2(100))",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "col2")
      (DataType
        (Whitespace " ")
        (KeywordVarchar2 "VARCHAR2")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")"))))
    (RParen ")")))"#
  );
}
