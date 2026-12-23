use super::*;

#[test]
fn postgres__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c TYPE VARCHAR(255)",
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
    (Identifier "c")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "255"))
          (RParen ")"))))))"#
  );
}

#[test]
fn postgres__alter_table__alter_column_type_using__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c TYPE INTEGER USING c::integer",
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
    (Identifier "c")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER"))
      (Whitespace " ")
      (KeywordUsing "USING")
      (TypeCastExpression
        (Whitespace " ")
        (Identifier "c")
        (DColon "::")
        (DataType
          (KeywordInteger "integer"))))))"#
  );
}

#[test]
fn postgres__alter_table__alter_column_set_data_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ALTER COLUMN c SET DATA TYPE BIGINT",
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
    (Identifier "c")
    (AlterColumnType
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordData "DATA")
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordBigint "BIGINT")))))"#
  );
}
