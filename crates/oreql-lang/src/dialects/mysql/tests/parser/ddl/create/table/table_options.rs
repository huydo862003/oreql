use super::*;

/// MySQL CREATE TABLE with AUTO_INCREMENT and PRIMARY KEY inline column constraints, ENGINE= without space
#[test]
fn mysql__ddl__create_table__auto_increment_pk_engine__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(100)) ENGINE=InnoDB",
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
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoIncrement "AUTO_INCREMENT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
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
          (Number "100"))
        (RParen ")"))))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Eq "=")
    (Identifier "InnoDB")))"#
  );
}

/// MySQL CREATE TABLE with ENGINE, AUTO_INCREMENT, and DEFAULT CHARSET table options
#[test]
fn mysql__create_table__engine_auto_increment_charset__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT) ENGINE = InnoDB AUTO_INCREMENT = 1 DEFAULT CHARSET = utf8mb4",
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
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "InnoDB"))
  (AutoIncrementProperty
    (Whitespace " ")
    (KeywordAutoIncrement "AUTO_INCREMENT")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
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
