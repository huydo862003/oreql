use super::*;

/// ALTER TABLE ADD CONSTRAINT PRIMARY KEY
#[test]
fn postgres__alter_table__add_constraint_pk__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__alter_table__owner_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t OWNER TO alice",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
