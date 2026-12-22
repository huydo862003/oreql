use super::*;

/// T-SQL ALTER TABLE ADD CONSTRAINT, DROP CONSTRAINT
#[test]
fn tsql__alter_table__add_drop_constraint__should_parse() {
  // ADD CONSTRAINT PRIMARY KEY
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD CONSTRAINT pk_t PRIMARY KEY CLUSTERED (id)",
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
    (Identifier "pk_t")
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (KeywordClustered "CLUSTERED")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
  // DROP CONSTRAINT
  assert_tree!(
    TsqlDialect,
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

/// T-SQL ALTER TABLE ADD CONSTRAINT UNIQUE / FOREIGN KEY
#[test]
fn tsql__alter_table__add_constraint_unique_fk__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD CONSTRAINT uq_col UNIQUE (col)",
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
    (Identifier "uq_col")
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "col"))
      (RParen ")"))))"#
  );
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD CONSTRAINT fk_col FOREIGN KEY (col) REFERENCES t2 (id)",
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
    (Identifier "fk_col")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "col"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "t2")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

/// T-SQL ALTER TABLE ADD CONSTRAINT DEFAULT val FOR col
#[test]
fn tsql__alter_table__add_constraint_default__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ADD CONSTRAINT df_col DEFAULT 0 FOR col",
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
    (Identifier "df_col")
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))
      (Whitespace " ")
      (KeywordFor "FOR")
      (Whitespace " ")
      (Identifier "col"))))"#
  );
}
