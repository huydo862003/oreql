use super::*;

/// MySQL ALTER TABLE ... CONVERT TO CHARACTER SET charset
#[test]
fn mysql__alter_table__convert_charset__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t CONVERT TO CHARACTER SET utf8mb4",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterConvertCharsetClause
    (Whitespace " ")
    (KeywordConvert "CONVERT")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordCharacterSet "CHARACTER SET")
    (Whitespace " ")
    (Identifier "utf8mb4")))"#
  );
}

/// MySQL ALTER TABLE ... CONVERT TO CHARACTER SET ... COLLATE
#[test]
fn mysql__alter_table__convert_charset_with_collate__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t CONVERT TO CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterConvertCharsetClause
    (Whitespace " ")
    (KeywordConvert "CONVERT")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordCharacterSet "CHARACTER SET")
    (Whitespace " ")
    (Identifier "utf8mb4")
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Identifier "utf8mb4_unicode_ci")))"#
  );
}

/// MySQL ALTER TABLE table options: ENGINE, AUTO_INCREMENT, CHARSET, COMMENT
#[test]
fn mysql__alter_table__table_options__should_parse() {
  // ENGINE
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ENGINE = InnoDB",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "InnoDB")))"#
  );
  // DEFAULT CHARSET
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DEFAULT CHARSET = utf8mb4",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (CharacterSetProperty
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordCharset "CHARSET")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "utf8mb4")))"#
  );
}

/// MySQL ALTER TABLE AUTO_INCREMENT, COMMENT, ROW_FORMAT table options
#[test]
fn mysql__alter_table__table_options_ii__should_parse() {
  // AUTO_INCREMENT
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t AUTO_INCREMENT = 100",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AutoIncrementProperty
    (Whitespace " ")
    (KeywordAutoIncrement "AUTO_INCREMENT")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))))"#
  );
  // COMMENT
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t COMMENT = 'my table'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
  // ROW_FORMAT
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ROW_FORMAT = DYNAMIC",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RowFormatProperty
    (Whitespace " ")
    (KeywordRowFormatUnderscore "ROW_FORMAT")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (KeywordDynamic "DYNAMIC")))"#
  );
}

/// MySQL ALTER TABLE t ALGORITHM = INPLACE
#[test]
fn mysql__alter_table__algorithm__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ALGORITHM = INPLACE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlgorithmProperty
    (Whitespace " ")
    (KeywordAlgorithm "ALGORITHM")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "INPLACE")))"#
  );
}

/// MySQL ALTER TABLE t LOCK = NONE
#[test]
fn mysql__alter_table__lock__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t LOCK = NONE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlLockProperty
    (Whitespace " ")
    (KeywordLock "LOCK")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "NONE")))"#
  );
}
