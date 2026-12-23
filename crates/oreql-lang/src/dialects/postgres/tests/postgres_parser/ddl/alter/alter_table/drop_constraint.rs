use super::*;

/// ALTER TABLE DROP CONSTRAINT (expected to fail until implemented)
#[test]
fn postgres__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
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
