use super::*;

#[test]
fn redshift__alter_table__add_column_not_null__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN status VARCHAR(10) NOT NULL DEFAULT 'active'",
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
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "status")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")")))
      (NotNullConstraint
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordNull "NULL"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (StringLiteral
          (Whitespace " ")
          (String "'active'"))))))"#
  );
}

#[test]
fn redshift__alter_table__add_column__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN email VARCHAR(256)",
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
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "email")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "256"))
          (RParen ")"))))))"#
  );
}

#[test]
fn redshift__alter_table__add_column_encode__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN id INT ENCODE LZO",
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
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "id")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (EncodeConstraint
        (Whitespace " ")
        (KeywordEncode "ENCODE")
        (Whitespace " ")
        (Identifier "LZO")))))"#
  );
}

#[test]
fn redshift__alter_table__add_column_with_default__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN c INT DEFAULT 0",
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
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))))))"#
  );
}

#[test]
fn redshift__alter_table__add_column_not_null_default__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN c INT NOT NULL DEFAULT 0",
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
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (NotNullConstraint
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordNull "NULL"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))))))"#
  );
}

#[test]
fn redshift__alter_table__add_column_if_not_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD COLUMN IF NOT EXISTS c INT",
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
    (KeywordColumn "COLUMN")
    (IfNotExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

#[test]
fn redshift__alter_table__add_column_schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE myschema.t ADD COLUMN c INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

#[test]
fn redshift__alter_table__add_column_without_column_keyword__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD c INT",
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
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

#[test]
fn redshift__alter_table__alter_diststyle_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER DISTSTYLE KEY DISTKEY col1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (AlterTableDistStyleClause
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (KeywordKey "KEY")
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (Whitespace " ")
    (Identifier "col1")))"#
  );
}

#[test]
fn redshift__alter_table__alter_interleaved_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER INTERLEAVED SORTKEY (col1, col2)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordInterleaved "INTERLEAVED")
  (AlterTableSortKeyClause
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "col1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "col2")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__alter_table__alter_compound_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COMPOUND SORTKEY (col1, col2)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordCompound "COMPOUND")
  (AlterTableSortKeyClause
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "col1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "col2")
    (RParen ")")))"#
  );
}
