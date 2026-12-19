use super::*;

#[test]
fn base__alter_table__with_add_constraint_unique__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT uq UNIQUE (email)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "uq")
  (UniqueConstraint
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "email")))
    (RParen ")")))"#
  );
}
