use super::*;

/// Hive `SHOW TABLES IN mydb` to list all tables in a specific database
#[test]
fn hive__show_tables_in__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TABLES IN mydb",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// Hive `SHOW COLUMNS IN t`: alternative to `SHOW COLUMNS FROM t`
#[test]
fn hive__show_columns_in__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW COLUMNS IN t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Hive `SET key = value` to configure session properties
#[test]
fn hive__set_property__should_parse() {
  assert_tree!(
    HiveDialect,
    "SET hive.exec.dynamic.partition = true",
    r#"(SetStatement
  (KeywordSet "SET")
  (DotExpression
    (Whitespace " ")
    (Identifier "hive")
    (Dot ".")
    (Identifier "exec")
    (Dot ".")
    (Identifier "dynamic")
    (Dot ".")
    (KeywordPartition "partition"))
  (Whitespace " ")
  (Eq "=")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "true")))"#
  );
}

/// Hive `ADD JAR /unquoted/path`: unquoted path wrapped in UnquotedPath node
#[test]
fn hive__add_jar_unquoted__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD JAR /path/to/my.jar",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (Identifier "JAR")
  (UnquotedPath
    (BinaryExpression
      (BinaryExpression
        (BinaryExpression
          (Operator
            (Whitespace " ")
            (Slash "/"))
          (Identifier "path"))
        (Operator
          (Slash "/"))
        (KeywordTo "to"))
      (Operator
        (Slash "/"))
      (DotExpression
        (Identifier "my")
        (Dot ".")
        (Identifier "jar")))))"#
  );
}

/// Hive `ADD FILE /unquoted/path`: unquoted path wrapped in UnquotedPath node
#[test]
fn hive__add_file_unquoted__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD FILE /path/to/file.txt",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (Identifier "FILE")
  (UnquotedPath
    (BinaryExpression
      (BinaryExpression
        (BinaryExpression
          (Operator
            (Whitespace " ")
            (Slash "/"))
          (Identifier "path"))
        (Operator
          (Slash "/"))
        (KeywordTo "to"))
      (Operator
        (Slash "/"))
      (DotExpression
        (Identifier "file")
        (Dot ".")
        (Identifier "txt")))))"#
  );
}

/// Hive `DFS -ls /user/hive`: HDFS shell command passthrough
#[test]
fn hive__dfs__should_parse() {
  assert_tree!(
    HiveDialect,
    "DFS -ls /user/hive",
    r#"(DfsStatement
  (KeywordDfs "DFS")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (Minus "-"))
    (BinaryExpression
      (BinaryExpression
        (Identifier "ls")
        (Operator
          (Whitespace " ")
          (Slash "/"))
        (KeywordUser "user"))
      (Operator
        (Slash "/"))
      (Identifier "hive"))))"#
  );
}
