use super::*;

#[test]
fn base__alter_table__with_add_constraint_foreign_key__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (dept_id) REFERENCES dept (id)",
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
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "dept_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

/// FK with ON DELETE CASCADE ON UPDATE SET NULL (ISO SQL referential actions)
#[test]
fn base__alter_table__with_add_constraint_fk_referential_actions__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (dept_id) REFERENCES dept (id) ON DELETE CASCADE ON UPDATE SET NULL",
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
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "dept_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")
        (OnDeleteAction
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (KeywordDelete "DELETE")
          (Whitespace " ")
          (KeywordCascade "CASCADE"))
        (OnUpdateAction
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (KeywordUpdate "UPDATE")
          (Whitespace " ")
          (KeywordSet "SET")
          (Whitespace " ")
          (KeywordNull "NULL"))))))"#
  );
}

/// DEFERRABLE INITIALLY DEFERRED - ISO SQL constraint timing (E141 extended)
#[test]
fn base__alter_table__with_add_constraint_deferrable__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (dept_id) REFERENCES dept (id) DEFERRABLE INITIALLY DEFERRED",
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
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "dept_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")
        (DeferrabilityClause
          (Whitespace " ")
          (KeywordDeferrable "DEFERRABLE"))
        (InitiallyClause
          (Whitespace " ")
          (KeywordInitially "INITIALLY")
          (Whitespace " ")
          (KeywordDeferred "DEFERRED"))))))"#
  );
}

/// FK with MATCH FULL referential match type - ISO SQL referential match types
#[test]
fn base__alter_table__with_add_constraint_fk_match_full__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (dept_id) REFERENCES dept (id) MATCH FULL",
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
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "dept_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")
        (FkMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (Whitespace " ")
          (KeywordFull "FULL"))))))"#
  );
}

/// FK with MATCH PARTIAL referential match type - ISO SQL
#[test]
fn base__alter_table__with_add_constraint_fk_match_partial__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (dept_id) REFERENCES dept (id) MATCH PARTIAL",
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
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "dept_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")
        (FkMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (Whitespace " ")
          (KeywordPartial "PARTIAL"))))))"#
  );
}

/// FK with MATCH SIMPLE referential match type - ISO SQL (default match type)
#[test]
fn base__alter_table__with_add_constraint_fk_match_simple__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (dept_id) REFERENCES dept (id) MATCH SIMPLE",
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
    (Identifier "fk")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "dept_id"))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (Identifier "id"))
        (RParen ")")
        (FkMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (Whitespace " ")
          (KeywordSimple "SIMPLE"))))))"#
  );
}
