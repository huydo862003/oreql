use super::*;

#[test]
fn redshift__alter_table__add_primary_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__alter_table__add_unique__should_parse() {
  assert_tree!(
    RedshiftDialect,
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

#[test]
fn redshift__alter_table__add_foreign_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE orders ADD CONSTRAINT fk FOREIGN KEY (customer_id) REFERENCES customers(id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "orders")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "customer_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "customers")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

#[test]
fn redshift__alter_table__add_check_constraint__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD CONSTRAINT chk CHECK (age > 0)",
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
    (Identifier "chk")
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "age")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")")))))"#
  );
}

#[test]
fn redshift__alter_table__drop_constraint_cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP CONSTRAINT pk CASCADE",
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
    (Identifier "pk")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

#[test]
fn redshift__alter_table__drop_constraint_if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP CONSTRAINT IF EXISTS pk",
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
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "pk")))"#
  );
}

#[test]
fn redshift__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP CONSTRAINT pk",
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
    (Identifier "pk")))"#
  );
}
