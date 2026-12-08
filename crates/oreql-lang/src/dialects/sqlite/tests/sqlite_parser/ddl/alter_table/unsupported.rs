use super::*;

/* ADD CONSTRAINT */

/// ALTER TABLE ADD CONSTRAINT is not supported in SQLite
#[test]
#[ignore]
fn add_constraint() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t ADD CONSTRAINT ck CHECK (a > 0)",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "ck")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0")
  (RParen ")"))"#
  );
}

/* DROP CONSTRAINT */

/// ALTER TABLE DROP CONSTRAINT is not supported in SQLite
#[test]
#[ignore]
fn drop_constraint() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t DROP CONSTRAINT ck",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
#[ignore]
fn alter_column() {
  assert_tree!(
    SqliteDialect,
    "ALTER TABLE t ALTER COLUMN a SET NOT NULL",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}
