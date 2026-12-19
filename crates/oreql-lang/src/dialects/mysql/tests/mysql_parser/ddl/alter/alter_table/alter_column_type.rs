use super::*;

/// ALTER TABLE ALTER COLUMN TYPE changes column type
#[test]
fn mysql__alter_table__alter_column_type() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ALTER COLUMN c TYPE VARCHAR(255)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "c"))
  (Whitespace " ")
  (KeywordType "TYPE")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "255"))
      (RParen ")"))))"#
  );
}
