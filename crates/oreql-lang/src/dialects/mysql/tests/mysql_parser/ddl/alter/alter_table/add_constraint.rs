use super::*;

/// ALTER TABLE ADD CONSTRAINT with PRIMARY KEY
#[test]
fn mysql__alter_table__add_constraint() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD CONSTRAINT pk PRIMARY KEY (id)",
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
  (Identifier "pk")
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

/// ALTER TABLE ADD UNIQUE INDEX (MySQL-specific, currently produces error node)
#[test]
fn mysql__alter_table__add_unique_index() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD UNIQUE INDEX idx (a)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (DataType
      (Whitespace " ")
      (KeywordIndex "INDEX")))
  (ErrorNode
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (RParen ")")))"#
  );
}
