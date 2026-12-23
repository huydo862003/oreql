use super::*;

/// DROP CONSTRAINT with CASCADE - ISO SQL referential action
#[test]
fn base__alter_table__drop_constraint_cascade__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP CONSTRAINT fk_ref CASCADE",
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
    (Identifier "fk_ref")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

/// DROP CONSTRAINT with RESTRICT - ISO SQL referential action
#[test]
fn base__alter_table__drop_constraint_restrict__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP CONSTRAINT fk_ref RESTRICT",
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
    (Identifier "fk_ref")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordRestrict "RESTRICT"))))"#
  );
}

/// DROP CONSTRAINT IF EXISTS - guard against missing constraint
#[test]
fn base__alter_table__drop_constraint_if_exists__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP CONSTRAINT IF EXISTS old_constraint",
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
    (Identifier "old_constraint")))"#
  );
}

#[test]
fn base__alter_table__with_drop_constraint__should_parse() {
  assert_tree!(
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

/// RENAME CONSTRAINT - ISO SQL constraint rename
#[test]
fn base__alter_table__rename_constraint__should_parse() {
  assert_tree!(
    "ALTER TABLE t RENAME CONSTRAINT old_fk TO new_fk",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "old_fk")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_fk")))"#
  );
}

/// VALIDATE CONSTRAINT - validate deferred constraint
#[test]
fn base__alter_table__validate_constraint__should_parse() {
  assert_tree!(
    "ALTER TABLE t VALIDATE CONSTRAINT fk_orders",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (ValidateConstraintClause
    (Whitespace " ")
    (KeywordValidate "VALIDATE")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_orders")))"#
  );
}
