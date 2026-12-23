use super::*;

#[test]
fn redshift__alter_table__set_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t SET SCHEMA myschema",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

#[test]
fn redshift__alter_table__alter_column_set_default__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN status SET DEFAULT 'active'",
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
    (Identifier "status")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (StringLiteral
        (Whitespace " ")
        (String "'active'")))))"#
  );
}

#[test]
fn redshift__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN a TYPE VARCHAR(255)",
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
    (Identifier "a")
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
