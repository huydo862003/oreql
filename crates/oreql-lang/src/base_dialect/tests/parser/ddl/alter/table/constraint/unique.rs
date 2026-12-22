use super::*;

#[test]
fn base__alter_table__with_add_constraint_unique__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT uq UNIQUE (email)",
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
    (Identifier "uq")
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "email"))
      (RParen ")"))))"#
  );
}

/// UNIQUE with NULLS DISTINCT - ISO SQL T591
#[test]
fn base__alter_table__with_add_constraint_unique_nulls_distinct__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT uq UNIQUE NULLS DISTINCT (email)",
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
    (Identifier "uq")
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (KeywordNulls "NULLS")
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "email"))
      (RParen ")"))))"#
  );
}

/// UNIQUE with NULLS NOT DISTINCT - Postgres NULLS NOT DISTINCT variant
#[test]
fn base__alter_table__with_add_constraint_unique_nulls_not_distinct__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT uq UNIQUE NULLS NOT DISTINCT (email)",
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
    (Identifier "uq")
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (KeywordNulls "NULLS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "email"))
      (RParen ")"))))"#
  );
}
