use super::*;

#[test]
fn base__alter_table__with_alter_column_type__should_parse() {
  assert_tree!(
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
