use super::*;

/* ADD CONSTRAINT */

/// ALTER TABLE ADD CONSTRAINT is not supported in SQLite
#[test]
fn sqlite__add_constraint() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t ADD CONSTRAINT ck CHECK (a > 0)",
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
  (Identifier "ck")
  (CheckConstraint
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (RParen ")"))))"#
  );
}

/* DROP CONSTRAINT */

/// ALTER TABLE DROP CONSTRAINT is not supported in SQLite
#[test]
fn sqlite__drop_constraint() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t DROP CONSTRAINT ck",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "ck"))"#
  );
}

/* ALTER COLUMN */

/// ALTER TABLE ALTER COLUMN is not supported in SQLite
#[test]
fn sqlite__alter_column() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t ALTER COLUMN a SET NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "a"))
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}
