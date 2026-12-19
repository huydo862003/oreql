use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__simple_create_table() {
  assert_tree!(
    "CREATE TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table_columns_and_constraints() {
  assert_tree!(
    "CREATE TABLE users (id INT PRIMARY KEY AUTO_INCREMENT, name VARCHAR(255) NOT NULL DEFAULT 'anon', email TEXT UNIQUE, CONSTRAINT fk_org FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE, CHECK (id > 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY"))
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoIncrement "AUTO_INCREMENT")))
  (Comma ",")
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
        (String "'anon'"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (Comma ",")
  (ForeignKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "fk_org"))
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "org_id")))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "orgs"))
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "id")))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))))
  (Comma ",")
  (CheckConstraint
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (RParen ")")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table_inline_like_and_index() {
  assert_tree!(
    "CREATE TABLE t (LIKE other INCLUDING DEFAULTS, id INT, INDEX idx_id (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "DEFAULTS"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (IndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx_id")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table_generated_and_identity() {
  assert_tree!(
    "CREATE TABLE t (id INT GENERATED ALWAYS AS IDENTITY, full_name TEXT GENERATED ALWAYS AS (first_name) STORED)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "full_name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (Identifier "first_name")
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}

/// Bare `AS (expr) [STORED|VIRTUAL]` computed column without `GENERATED` prefix
#[test]
fn base__create_table_bare_as_computed_column() {
  assert_tree!(
    "CREATE TABLE t (full_name TEXT AS (first_name) VIRTUAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "full_name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (Identifier "first_name")
        (RParen ")"))
      (Whitespace " ")
      (KeywordVirtual "VIRTUAL")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_with_modifiers() {
  assert_tree!(
    "CREATE OR REPLACE TEMPORARY TABLE IF NOT EXISTS t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table_multiset_volatile() {
  assert_tree!(
    "CREATE MULTISET VOLATILE TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMultiset "MULTISET")
  (Whitespace " ")
  (KeywordVolatile "VOLATILE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table_typed_table_with_of_clause() {
  assert_tree!(
    "CREATE TABLE t OF my_type",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (TypeReference
      (Whitespace " ")
      (Identifier "my_type"))))"#,
    vec![]
  );
}

#[test]
fn base__create_table_cta_optional_column_types() {
  assert_tree!(
    "CREATE TABLE t (a, b NOT NULL, c INT DEFAULT 1) AS other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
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
        (Number "1"))))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );
}

#[test]
fn base__create_table_unrecognized_prefix_modifier_recovers_to_table() {
  assert_tree!(
    "CREATE UNKNOWN TABLE t (a INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (ErrorNode
    (Whitespace " ")
    (KeywordUnknown "UNKNOWN"))
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" }]
  );
}

#[test]
fn base__create_table_schema_recovers_from_unexpected_tokens() {
  assert_tree!(
    "CREATE TABLE t (id INT ???, name TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (ErrorNode
    (Whitespace " ")
    (DQuestion "??")
    (Question "?"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn base__create_table_column_list_recovers_from_unexpected_tokens() {
  assert_tree!(
    "CREATE TABLE t (PRIMARY KEY (a ???, b))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (PrimaryKeyConstraint
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "a")))
    (ErrorNode
      (Whitespace " ")
      (DQuestion "??")
      (Question "?"))
    (Comma ",")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "b")))
    (RParen ")"))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn base__create_table_trailing_garbage_wrapped_in_error_node() {
  assert_tree!(
    "CREATE TABLE t (id INT) GARBAGE ???",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (ErrorNode
    (Whitespace " ")
    (Identifier "GARBAGE")
    (Whitespace " ")
    (DQuestion "??")
    (Question "?")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn base__create_unknown_object_wrapped_in_error_node() {
  assert_tree!(
    "CREATE UNKNOWN_THING foo",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "UNKNOWN_THING")
  (Whitespace " ")
  (Identifier "foo"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}

#[test]
fn base__create_table_non_cta_requires_column_types() {
  assert_tree!(
    "CREATE TABLE t (a, b)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType))
  (RParen ")"))"#,
    vec![
      OreqlDiagnosticKind::ExpectedIdentifier,
      OreqlDiagnosticKind::ExpectedIdentifier,
    ]
  );
}
