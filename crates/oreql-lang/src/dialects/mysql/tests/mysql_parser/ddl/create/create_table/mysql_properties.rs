use super::*;

#[test]
fn mysql__create_table__properties__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE users (id INT) AUTO_INCREMENT = 100 COLLATE = utf8mb4_unicode_ci COMMENT = 'users' ROW_FORMAT = DYNAMIC",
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
      (KeywordInt "INT")))
  (RParen ")")
  (AutoIncrementProperty
    (Whitespace " ")
    (KeywordAutoIncrement "AUTO_INCREMENT")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "100")))
  (CollateProperty
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "utf8mb4_unicode_ci"))
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'users'")))
  (RowFormatProperty
    (Whitespace " ")
    (KeywordRowFormat "ROW_FORMAT")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (KeywordDynamic "DYNAMIC")))"#
  );
}

#[test]
fn mysql__create_table__engine_and_comment_before_collate__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) ENGINE = InnoDB COLLATE = utf8mb4_unicode_ci COMMENT = 'tbl' COLLATE = utf8mb4_bin",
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
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "InnoDB"))
  (CollateProperty
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "utf8mb4_unicode_ci"))
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'tbl'")))
  (CollateProperty
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "utf8mb4_bin")))"#
  );
}
