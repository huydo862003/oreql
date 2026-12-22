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
  (Whitespace " ")
  (Identifier "t")
  (ValidateConstraintClause
    (Whitespace " ")
    (KeywordValidate "VALIDATE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_c")))"#
  );
}

#[test]
fn postgres__alter_table__validate_constraint__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE myschema.t VALIDATE CONSTRAINT chk_a",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (ValidateConstraintClause
    (Whitespace " ")
    (KeywordValidate "VALIDATE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "chk_a")))"#
  );
}

#[test]
fn postgres__alter_table__validate_constraint__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t VALIDATE CONSTRAINT \"my_check\"",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (ValidateConstraintClause
    (Whitespace " ")
    (KeywordValidate "VALIDATE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "\"my_check\"")))"#
  );
}
