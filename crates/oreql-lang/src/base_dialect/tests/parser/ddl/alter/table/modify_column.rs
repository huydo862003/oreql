use super::*;

#[test]
fn base__alter_table__alter_column_set_default__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c SET DEFAULT 42",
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
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "42")))))"#
  );
}

#[test]
fn base__alter_table__alter_column_drop_default__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c DROP DEFAULT",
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
    (AlterColumnDropDefault
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordDefault "DEFAULT"))))"#
  );
}

#[test]
fn base__alter_table__alter_column_set_not_null__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c SET NOT NULL",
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
    (AlterColumnSetNotNull
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}

#[test]
fn base__alter_table__alter_column_drop_not_null__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c DROP NOT NULL",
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
    (AlterColumnDropNotNull
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}

#[test]
fn base__alter_table__alter_column_set_data_type__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c SET DATA TYPE TEXT",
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
        (KeywordText "TEXT")))))"#
  );
}

#[test]
fn base__alter_table__with_alter_column_type__should_parse() {
  assert_tree!(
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

/// ALTER COLUMN DROP IDENTITY - ISO SQL F384
#[test]
fn base__alter_table__alter_column_drop_identity__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c DROP IDENTITY",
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
    (AlterColumnDropIdentity
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY"))))"#
  );
}

/// ALTER COLUMN DROP EXPRESSION - ISO SQL F385
#[test]
fn base__alter_table__alter_column_drop_expression__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c DROP EXPRESSION",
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
    (AlterColumnDropExpression
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordExpression "EXPRESSION"))))"#
  );
}

/// ALTER COLUMN SET GENERATED ALWAYS - ISO SQL F386
#[test]
fn base__alter_table__alter_column_set_generated_always__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c SET GENERATED ALWAYS",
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
    (AlterColumnSetGenerated
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS"))))"#
  );
}

/// ALTER COLUMN SET GENERATED BY DEFAULT - ISO SQL F386
#[test]
fn base__alter_table__alter_column_set_generated_by_default__should_parse() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN c SET GENERATED BY DEFAULT",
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
    (AlterColumnSetGenerated
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordBy "BY")
      (Whitespace " ")
      (KeywordDefault "DEFAULT"))))"#
  );
}
