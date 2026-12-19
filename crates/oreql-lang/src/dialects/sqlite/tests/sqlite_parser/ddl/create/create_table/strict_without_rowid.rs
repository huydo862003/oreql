use super::*;

#[test]
fn sqlite__create_table__without_rowid_and_strict__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE kv (k TEXT PRIMARY KEY, v BLOB) WITHOUT ROWID, STRICT",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "kv"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "k")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "v")
    (DataType
      (Whitespace " ")
      (KeywordVarbinary "BLOB")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID"))
  (Comma ",")
  (StrictProperty
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}

#[test]
fn sqlite__create_table__strict_and_without_rowid_comma__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE kv (k TEXT PRIMARY KEY) STRICT, WITHOUT ROWID",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "kv"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "k")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (StrictProperty
    (Whitespace " ")
    (KeywordStrict "STRICT"))
  (Comma ",")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID")))"#
  );
}

#[test]
fn sqlite__create_table__without_rowid_and_strict_no_comma__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE kv (k TEXT PRIMARY KEY) WITHOUT ROWID STRICT",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "kv"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "k")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID"))
  (StrictProperty
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}

#[test]
fn sqlite__create_table__post_schema_leading_comma__should_recover() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE kv (k TEXT PRIMARY KEY), STRICT",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "kv"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "k")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (ErrorNode
    (Comma ",")
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}

#[test]
fn sqlite__create_table__post_schema_trailing_comma__should_recover() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE kv (k TEXT PRIMARY KEY) WITHOUT ROWID,",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "kv"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "k")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID"))
  (ErrorNode
    (Comma ",")))"#
  );
}

#[test]
fn sqlite__create_table__post_schema_double_comma__should_recover() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE kv (k TEXT PRIMARY KEY) WITHOUT ROWID,, STRICT",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "kv"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "k")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID"))
  (ErrorNode
    (Comma ",")
    (Comma ",")
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}
