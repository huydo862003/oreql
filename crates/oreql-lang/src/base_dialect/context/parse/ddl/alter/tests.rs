use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::tests::utils::TestBaseDialect;
use crate::{OreqlDiagnosticKind, OreqlStringPool, assert_tree};

#[test]
fn alter_table_add_column_with_type() {
  assert_tree!(
    "ALTER TABLE t ADD COLUMN name VARCHAR(255)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "255"))
        (RParen ")")))))"#
  );
}

#[test]
fn alter_table_drop_column_cascade() {
  assert_tree!(
    "ALTER TABLE t DROP COLUMN name CASCADE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "name")
  (Whitespace " ")
  (KeywordCascade "CASCADE"))"#
  );
}

#[test]
fn alter_table_rename_column() {
  assert_tree!(
    "ALTER TABLE t RENAME COLUMN old TO new",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "old")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "new"))"#
  );
}

#[test]
fn alter_table_alter_column_type() {
  assert_tree!(
    "ALTER TABLE t ALTER COLUMN name TYPE INT",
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
  (Whitespace " ")
  (Identifier "name")
  (Whitespace " ")
  (KeywordType "TYPE")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT")))"#
  );
}

#[test]
fn alter_table_add_constraint_pk() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT pk PRIMARY KEY (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "pk")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")")))"#
  );
}

#[test]
fn alter_table_add_column() {
  assert_tree!(
    "ALTER TABLE t ADD col INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))))"#
  );
}

#[test]
fn alter_table_drop_column() {
  assert_tree!(
    "ALTER TABLE t DROP COLUMN col",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "col"))"#
  );
}

#[test]
fn alter_table_rename_to() {
  assert_tree!(
    "ALTER TABLE t RENAME TO t2",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "t2")))"#
  );
}

#[test]
fn alter_view_rename_to() {
  assert_tree!(
    "ALTER VIEW v1 RENAME TO v2",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v1"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}

#[test]
fn alter_unknown_object_emits_diagnostic() {
  let pool = OreqlStringPool::new("ALTER FOOBAR t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "TABLE, VIEW, INDEX, SCHEMA, DATABASE, or other object type",
    }]
  );
}

#[test]
fn alter_table_multiple_comma_separated_actions() {
  assert_tree!(
    "ALTER TABLE t ADD COLUMN a INT, DROP COLUMN b",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn alter_table_trailing_comma_emits_diagnostic() {
  let pool = OreqlStringPool::new("ALTER TABLE t ADD COLUMN a INT,");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "ALTER TABLE action",
    }]
  );
}

#[test]
fn alter_table_empty_actions_emits_diagnostic() {
  let pool = OreqlStringPool::new("ALTER TABLE t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "ALTER TABLE action",
    }]
  );
}

#[test]
fn alter_schema_uses_schema_reference() {
  assert_tree!(
    "ALTER SCHEMA s1 RENAME TO s2",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "s1"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "s2")))"#
  );
}
