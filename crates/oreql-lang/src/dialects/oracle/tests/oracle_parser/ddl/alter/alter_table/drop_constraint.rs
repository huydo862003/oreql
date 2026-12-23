use super::*;

#[test]
fn oracle__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP CONSTRAINT pk_t",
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
    (Identifier "pk_t")))"#
  );
}
