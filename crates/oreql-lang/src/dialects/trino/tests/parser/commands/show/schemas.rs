use super::*;

/// Trino `SHOW TABLES FROM myschema`: list tables in a named schema
#[test]
fn trino__show_tables_from__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW TABLES FROM myschema",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

/// Trino `SHOW SCHEMAS FROM mycatalog`: list schemas in a named catalog
#[test]
fn trino__show_schemas_from__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW SCHEMAS FROM mycatalog",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "SCHEMAS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "mycatalog")))"#
  );
}

/// Trino `SHOW CATALOGS`: list all catalogs registered in the cluster
#[test]
fn trino__show_catalogs__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW CATALOGS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "CATALOGS"))"#
  );
}

/// Trino `SHOW FUNCTIONS LIKE 'date%'`: list built-in functions matching a LIKE pattern
#[test]
fn trino__show_functions_like__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW FUNCTIONS LIKE 'date%'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "FUNCTIONS")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'date%'")))"#
  );
}
