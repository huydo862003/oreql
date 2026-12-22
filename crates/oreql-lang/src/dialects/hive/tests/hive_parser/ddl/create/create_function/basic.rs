use super::*;

#[test]
fn hive__create_function__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE FUNCTION myudf AS 'com.example.MyUDF'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'"))"#
  );
}

#[test]
fn hive__create_function__temporary__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TEMPORARY FUNCTION myudf AS 'com.example.MyUDF'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'"))"#
  );
}

#[test]
fn hive__create_function__using_jar__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE FUNCTION myudf AS 'com.example.MyUDF' USING JAR 'hdfs:///jars/myudf.jar'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "JAR")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs:///jars/myudf.jar'")))"#
  );
}

#[test]
fn hive__create_function__temporary_using_jar__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TEMPORARY FUNCTION myudf AS 'com.example.MyUDF' USING JAR '/path/myudf.jar', FILE '/path/config.xml'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "JAR")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/myudf.jar'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "FILE")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/config.xml'")))"#
  );
}
