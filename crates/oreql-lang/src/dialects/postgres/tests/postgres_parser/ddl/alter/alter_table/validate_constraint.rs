use super::*;

#[test]
fn postgres__alter_table__validate_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t VALIDATE CONSTRAINT fk_c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (ValidateConstraintClause
    (Whitespace " ")
    (KeywordValidate "VALIDATE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_c")))"#
  );
}
