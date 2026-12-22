use super::*;

/// DuckDB ALTER TABLE SET table options (1.5+)
#[test]
fn duckdb__alter_table__set_options__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t SET (key = 'value')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (LParen "(")
  (KeywordKey "key")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'value'"))
  (RParen ")"))"#
  );
}

/// DuckDB ALTER TABLE RESET table option
#[test]
fn duckdb__alter_table__reset_option__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t RESET (key)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DuckdbAlterTableResetClause
    (Whitespace " ")
    (KeywordReset "RESET")
    (Whitespace " ")
    (LParen "(")
    (KeywordKey "key")
    (RParen ")")))"#
  );
}
