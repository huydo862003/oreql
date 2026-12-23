use super::*;

#[test]
fn oracle__alter_table__add_virtual_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ADD (total_price AS (qty * price))",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "total_price")
      (GeneratedExpressionConstraint
        (Whitespace " ")
        (KeywordAs "AS")
        (ParenExpression
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "qty")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (Whitespace " ")
            (Identifier "price"))
          (RParen ")"))))
    (RParen ")")))"#
  );
}

#[test]
fn oracle__alter_table__add_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ADD COLUMN name VARCHAR(50)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "name")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "50"))
          (RParen ")"))))))"#
  );
}

#[test]
fn oracle__alter_table__add_constraint_pk__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t ADD CONSTRAINT pk_t PRIMARY KEY (id)",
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
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")"))))"#
  );
}
