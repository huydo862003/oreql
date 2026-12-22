use super::*;

/// T-SQL inline INDEX within CREATE TABLE column list
#[test]
fn tsql__create_table__inline_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, INDEX idx NONCLUSTERED (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (InlineIndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// T-SQL CREATE TABLE column inline CONSTRAINT PRIMARY KEY CLUSTERED
#[test]
fn tsql__create_table__constraint_clustered_pk__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT CONSTRAINT pk PRIMARY KEY CLUSTERED)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "pk")
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (KeywordClustered "CLUSTERED")))
  (RParen ")"))"#
  );
}

/// T-SQL CONSTRAINT name CHECK (expr) NOT FOR REPLICATION - column-level check constraint
#[test]
fn tsql__create_table__check_not_for_replication__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT CONSTRAINT name CHECK (col > 0) NOT FOR REPLICATION)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (CheckConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "name"))
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "col")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))
      (NotForReplicationClause
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordFor "FOR")
        (Whitespace " ")
        (KeywordReplication "REPLICATION"))))
  (RParen ")"))"#
  );
}

/// T-SQL FOREIGN KEY REFERENCES ... NOT FOR REPLICATION - column-level FK constraint
#[test]
fn tsql__create_table__fk_not_for_replication__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT FOREIGN KEY REFERENCES t2(col) NOT FOR REPLICATION)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "t2")
        (LParen "(")
        (OrderedExpression
          (Identifier "col"))
        (RParen ")")
        (NotForReplicationClause
          (Whitespace " ")
          (KeywordNot "NOT")
          (Whitespace " ")
          (KeywordFor "FOR")
          (Whitespace " ")
          (KeywordReplication "REPLICATION")))))
  (RParen ")"))"#
  );
}
