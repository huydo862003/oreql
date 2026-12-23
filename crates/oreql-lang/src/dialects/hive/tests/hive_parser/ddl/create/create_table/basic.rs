use super::*;

#[test]
fn hive__create_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT, name STRING)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__column_comment__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT COMMENT 'primary key')"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (CommentConstraint
      (Whitespace " ")
      (KeywordComment "COMMENT")
      (StringLiteral
        (Whitespace " ")
        (String "'primary key'"))))
  (RParen ")"))"#
  );
}

#[test]
fn hive__create_table__table_comment__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id INT) COMMENT 'my table'"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
}

#[test]
fn hive__create_table__temporary__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TEMPORARY TABLE t (id INT)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
fn hive__create_table__like__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t LIKE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "other")))"#
  );
}

#[test]
fn hive__create_table__like_external__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE EXTERNAL TABLE t LIKE other LOCATION '/data/t'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "other"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}

#[test]
fn hive__create_table__not_null_constraint__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id INT NOT NULL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (RParen ")"))"#
  );
}
