use super::*;

#[test]
fn oracle__alter_table__multi_column_add_drop__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ADD (a INT, b VARCHAR2(20))",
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
      (KeywordA "a")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "b")
      (DataType
        (Whitespace " ")
        (KeywordVarchar2 "VARCHAR2")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "20"))
          (RParen ")"))))
    (RParen ")")))"#
  );
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP (a, b)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (LParen "(")
    (KeywordA "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")")))"#
  );
}
