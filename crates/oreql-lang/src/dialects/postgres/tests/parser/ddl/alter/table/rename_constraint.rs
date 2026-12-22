use super::*;

#[test]
fn postgres__alter_table__rename_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME CONSTRAINT old_c TO new_c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "old_c")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_c")))"#
  );
}

#[test]
fn postgres__alter_table__rename_constraint__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME CONSTRAINT \"old_chk\" TO \"new_chk\"",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "\"old_chk\"")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_chk\"")))"#
  );
}

#[test]
fn postgres__alter_table__rename_constraint__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE myschema.t RENAME CONSTRAINT chk_a TO chk_b",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "chk_a")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "chk_b")))"#
  );
}
