use super::*;

#[test]
fn mysql__create_table__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// MySQL CREATE TABLE IF NOT EXISTS and column COMMENT
#[test]
fn mysql__create_table__if_not_exists_and_col_comment__should_parse() {
  // IF NOT EXISTS
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE IF NOT EXISTS t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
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
  // column COMMENT
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT COMMENT 'my col')",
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
        (String "'my col'"))))
  (RParen ")"))"#
  );
}

/// MySQL CREATE TABLE with COMMENT table option
#[test]
fn mysql__create_table__comment__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT) COMMENT = 'my table'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
}
