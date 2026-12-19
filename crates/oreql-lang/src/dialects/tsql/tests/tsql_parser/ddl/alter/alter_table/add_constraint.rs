use super::*;

#[test]
fn tsql__alter_table__add_pk_constraint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE emp ADD CONSTRAINT pk_emp PRIMARY KEY (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "pk_emp")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")")))"#
  );
}
