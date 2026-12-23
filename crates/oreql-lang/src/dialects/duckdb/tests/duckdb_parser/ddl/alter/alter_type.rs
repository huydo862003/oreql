use super::*;

#[test]
fn duckdb__alter_type__rename__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TYPE mood RENAME TO new_mood",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mood")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_mood")))"#
  );
}

/// DuckDB does not support ALTER TYPE ADD VALUE; trailing tokens go to ErrorNode
#[test]
fn duckdb__alter_type__add_value__unsupported__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TYPE mood ADD VALUE 'excited'",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (String "'excited'"))"#
  );
}
