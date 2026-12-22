use super::*;

/// Hive CREATE DATABASE with COMMENT, LOCATION, and WITH DBPROPERTIES
#[test]
fn hive__create_database__with_properties__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE DATABASE IF NOT EXISTS mydb COMMENT 'my db' LOCATION '/path' WITH DBPROPERTIES ('owner'='me')",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mydb")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my db'")))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/path'")))
  (Whitespace " ")
  (KeywordWith "WITH")
  (TablePropertiesProperty
    (Whitespace " ")
    (KeywordDbproperties "DBPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'owner'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'me'")))
      (RParen ")"))))"#
  );
}

/// Hive CREATE DATABASE with MANAGEDLOCATION (Hive 4.0+)
#[test]
fn hive__create_database__managedlocation__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE DATABASE mydb MANAGEDLOCATION '/managed'",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (LocationProperty
    (Whitespace " ")
    (KeywordManagedlocation "MANAGEDLOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/managed'"))))"#
  );
}

/// Hive `CREATE SCHEMA mydb` to create a new schema (same as CREATE DATABASE)
#[test]
fn hive__create_schema__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE SCHEMA mydb",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
