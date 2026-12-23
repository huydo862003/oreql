use super::*;

/// ALTER TABLE ADD CONSTRAINT with PRIMARY KEY
#[test]
fn mysql__alter_table__add_constraint__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__alter_table__add_unique_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD UNIQUE INDEX idx (a)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddIndexClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (RParen ")")))"#
  );
}

#[test]
fn mysql__alter_table__add_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD INDEX idx_name (name)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddIndexClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx_name")
    (Whitespace " ")
    (LParen "(")
    (Identifier "name")
    (RParen ")")))"#
  );
}
