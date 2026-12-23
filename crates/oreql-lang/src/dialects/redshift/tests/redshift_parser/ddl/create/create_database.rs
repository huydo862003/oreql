use super::*;

#[test]
fn redshift__create_database__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE DATABASE mydb",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn redshift__create_database__owner__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE DATABASE mydb OWNER alice",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (Whitespace " ")
  (KeywordOwner "OWNER")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn redshift__create_database__connection_limit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE DATABASE mydb CONNECTION LIMIT 100",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (ConnectionLimitProperty
    (Whitespace " ")
    (KeywordConnection "CONNECTION")
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))))"#
  );
}

#[test]
fn redshift__create_database__collation__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE DATABASE mydb COLLATE CASE_INSENSITIVE",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (CollateProperty
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Identifier "CASE_INSENSITIVE")))"#
  );
}
