use super::*;

/// DuckDB ALTER TABLE ADD PRIMARY KEY (col)
#[test]
fn duckdb__alter_table__add_primary_key__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ADD PRIMARY KEY (col)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "col"))
      (RParen ")"))))"#
  );
}

/// DuckDB ALTER TABLE ADD UNIQUE (col)
#[test]
fn duckdb__alter_table__add_unique__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ADD UNIQUE (col)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "col"))
      (RParen ")"))))"#
  );
}
