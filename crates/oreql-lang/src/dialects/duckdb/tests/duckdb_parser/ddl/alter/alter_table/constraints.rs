use super::*;

#[test]
fn duckdb__alter_table__add_constraint_primary_key__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ADD CONSTRAINT pk PRIMARY KEY (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "pk")
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")"))))"#
  );
}

#[test]
fn duckdb__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t DROP CONSTRAINT pk",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "pk")))"#
  );
}
