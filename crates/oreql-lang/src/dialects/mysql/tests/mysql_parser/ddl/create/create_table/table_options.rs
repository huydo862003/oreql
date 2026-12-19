use super::*;

/// ENGINE=InnoDB table option
#[test]
fn mysql__create_table__engine_innodb() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) ENGINE=InnoDB",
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
    (Eq "=")
    (Identifier "InnoDB")))"#
  );
}

/// ENGINE=MyISAM with DEFAULT CHARSET=utf8mb4
#[test]
fn mysql__create_table__engine_myisam_with_charset() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT) ENGINE=MyISAM DEFAULT CHARSET=utf8mb4",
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
    (Eq "=")
    (Identifier "MyISAM"))
  (CharacterSetProperty
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordCharset "CHARSET")
    (Eq "=")
    (Identifier "utf8mb4")))"#
  );
}

/// AUTO_INCREMENT column constraint with PRIMARY KEY table constraint
#[test]
fn mysql__create_table__auto_increment_primary_key() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT AUTO_INCREMENT, PRIMARY KEY (id))",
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
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoIncrement "AUTO_INCREMENT")))
  (Comma ",")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")"))
  (RParen ")"))"#
  );
}
