use super::*;

/// Databricks : cache a table in memory
#[test]
fn databricks__cache_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CACHE TABLE t",
    r#"(CacheStatement
  (KeywordCache "CACHE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks : remove a table from the memory cache
#[test]
fn databricks__uncache_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "UNCACHE TABLE t",
    r#"(UncacheStatement
  (KeywordUncache "UNCACHE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks `CLEAR CACHE`: remove all cached tables from memory
#[test]
fn databricks__clear_cache__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CLEAR CACHE",
    r#"(ClearCacheStatement
  (KeywordClear "CLEAR")
  (Whitespace " ")
  (KeywordCache "CACHE"))"#
  );
}

/// Databricks `REFRESH TABLE t`: refresh table metadata and cached data
#[test]
fn databricks__refresh_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "REFRESH TABLE t",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks `REFRESH FUNCTION f`: refresh a function definition
///
/// Databricks `REFRESH FUNCTION f`: refresh a function definition
#[test]
fn databricks__refresh_function__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "REFRESH FUNCTION f",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f"))"#
  );
}

/// Databricks `RESET spark.sql.shuffle.partitions`: reset config property to default
#[test]
fn databricks__reset_config__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "RESET spark.sql.shuffle.partitions",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (DotExpression
    (Whitespace " ")
    (Identifier "spark")
    (Dot ".")
    (Identifier "sql")
    (Dot ".")
    (Identifier "shuffle")
    (Dot ".")
    (Identifier "partitions")))"#
  );
}

/// Databricks `USE myschema`: set default schema
#[test]
fn databricks__use_schema__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "USE myschema",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// Databricks `USE CATALOG mycatalog`: set Unity Catalog default catalog
#[test]
fn databricks__use_catalog__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "USE CATALOG mycatalog",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (KeywordCatalog "CATALOG")
  (Whitespace " ")
  (Identifier "mycatalog"))"#
  );
}

/// Databricks `SET spark.sql.shuffle.partitions = 200`: set a Spark configuration property
#[test]
fn databricks__set_config__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SET spark.sql.shuffle.partitions = 200",
    r#"(SetStatement
  (KeywordSet "SET")
  (DotExpression
    (Whitespace " ")
    (Identifier "spark")
    (Dot ".")
    (Identifier "sql")
    (Dot ".")
    (Identifier "shuffle")
    (Dot ".")
    (Identifier "partitions"))
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "200")))"#
  );
}

/// Databricks `SHOW TABLES IN myschema`: list tables in a schema
#[test]
fn databricks__show_tables_in__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SHOW TABLES IN myschema",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// Databricks `SHOW DATABASES`: list all databases/schemas
#[test]
fn databricks__show_databases__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATABASES"))"#
  );
}
