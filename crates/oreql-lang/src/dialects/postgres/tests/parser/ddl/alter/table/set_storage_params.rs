use super::*;

/// Postgres ALTER TABLE SET storage parameters
#[test]
fn postgres__alter_table__set_storage_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t SET (autovacuum_enabled = false)",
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
  (Identifier "autovacuum_enabled")
  (Whitespace " ")
  (Eq "=")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "false"))
  (RParen ")"))"#
  );
}

/// Postgres ALTER TABLE RESET storage parameters
#[test]
fn postgres__alter_table__reset_storage_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RESET (autovacuum_enabled)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordReset "RESET")
  (Whitespace " ")
  (LParen "(")
  (Identifier "autovacuum_enabled")
  (RParen ")"))"#
  );
}
