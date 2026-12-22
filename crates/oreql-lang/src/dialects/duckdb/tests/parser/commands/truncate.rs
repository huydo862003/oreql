use super::*;

#[test]
fn duckdb__truncate__schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "TRUNCATE TABLE schema1.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "schema1")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn duckdb__truncate__without_keyword_schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "TRUNCATE schema1.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (DotExpression
    (Whitespace " ")
    (Identifier "schema1")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn duckdb__truncate__deep_schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "TRUNCATE TABLE catalog1.schema1.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "catalog1")
    (Dot ".")
    (Identifier "schema1")
    (Dot ".")
    (Identifier "t")))"#
  );
}
