use super::*;

#[test]
fn oracle__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ALTER COLUMN name TYPE VARCHAR(200)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "name")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "200"))
          (RParen ")"))))))"#
  );
}
