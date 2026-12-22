use super::*;

/// DuckDB `CREATE SECRET s (TYPE S3, KEY_ID 'key', SECRET 'sec', REGION 'us-east-1')`
#[test]
fn duckdb__create_secret__s3__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE SECRET s (TYPE S3, KEY_ID 'key', SECRET 'sec', REGION 'us-east-1')",
    r#"(DuckdbCreateSecretStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSecret "SECRET")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (LParen "(")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "S3")
  (Comma ",")
  (Whitespace " ")
  (Identifier "KEY_ID")
  (Whitespace " ")
  (String "'key'")
  (Comma ",")
  (Whitespace " ")
  (KeywordSecret "SECRET")
  (Whitespace " ")
  (String "'sec'")
  (Comma ",")
  (Whitespace " ")
  (Identifier "REGION")
  (Whitespace " ")
  (String "'us-east-1'")
  (RParen ")"))"#
  );
}

/// DuckDB `DROP SECRET IF EXISTS s`
#[test]
fn duckdb__drop_secret__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP SECRET IF EXISTS s",
    r#"(DuckdbDropSecretStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSecret "SECRET")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s"))"#
  );
}
