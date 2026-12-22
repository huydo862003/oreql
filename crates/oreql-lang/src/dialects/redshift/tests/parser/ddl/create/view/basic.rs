use super::*;

/// Redshift CREATE VIEW WITH NO SCHEMA BINDING: late binding to referenced objects
#[test]
fn redshift__create_view__no_schema_binding__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW v AS SELECT 1 WITH NO SCHEMA BINDING",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (SchemaBindingClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordBinding "BINDING")))"#
  );
}

/// Redshift CREATE VIEW WITH SCHEMA BINDING: early binding
#[test]
fn redshift__create_view__schema_binding__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW v AS SELECT 1 WITH SCHEMA BINDING",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (SchemaBindingClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordBinding "BINDING")))"#
  );
}

/// Redshift CREATE OR REPLACE VIEW
#[test]
fn redshift__create_view__or_replace__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Redshift DROP VIEW IF EXISTS v CASCADE
#[test]
fn redshift__drop_view__if_exists_cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP VIEW IF EXISTS v CASCADE",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
