use super::*;

#[test]
fn redshift__create_view__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW v AS SELECT 1",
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
          (Number "1"))))))"#
  );
}

#[test]
fn redshift__create_view__with_no_schema_binding__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW v AS SELECT a FROM t WITH NO SCHEMA BINDING",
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
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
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

#[test]
fn redshift__create_view__or_replace__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE VIEW v AS SELECT a FROM t",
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
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn redshift__create_view__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW myschema.v AS SELECT a FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn redshift__create_view__with_column_list__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW v (col1, col2) AS SELECT a, b FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (LParen "(")
  (Identifier "col1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn redshift__create_view__with_schema_binding__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE VIEW v AS SELECT a FROM t WITH SCHEMA BINDING",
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
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
  (SchemaBindingClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordBinding "BINDING")))"#
  );
}
