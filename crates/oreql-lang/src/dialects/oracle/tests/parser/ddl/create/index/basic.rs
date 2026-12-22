use super::*;

/// Oracle `CREATE BITMAP JOIN INDEX idx ON t(col) FROM t1, t2 WHERE ...` bitmap join index
#[test]
fn oracle__create_bitmap_join_index__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE BITMAP JOIN INDEX idx ON emp(dept.name) FROM emp, dept WHERE emp.deptno = dept.deptno",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordBitmap "BITMAP")
    (Whitespace " ")
    (KeywordJoin "JOIN"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "emp")
  (LParen "(")
  (OrderedExpression
    (DotExpression
      (Identifier "dept")
      (Dot ".")
      (Identifier "name")))
  (RParen ")")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "dept")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "emp")
        (Dot ".")
        (Identifier "deptno"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "dept")
        (Dot ".")
        (Identifier "deptno")))))"#
  );
}

/// Oracle CREATE INDEX basic
#[test]
fn oracle__create_index__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// Oracle CREATE INDEX with TABLESPACE (CreateIndexStatement with KeywordTablespace)
#[test]
fn oracle__create_index__tablespace__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx ON t (col) TABLESPACE ts",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (Whitespace " ")
  (KeywordTablespace "TABLESPACE")
  (Whitespace " ")
  (Identifier "ts"))"#
  );
}

/// Oracle CREATE INDEX function-based (CallExpression in OrderedExpression)
#[test]
fn oracle__create_index__function_based__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx ON t (LOWER(col))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (CallExpression
      (Identifier "LOWER")
      (LParen "(")
      (Identifier "col")
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Oracle CREATE BITMAP INDEX
#[test]
fn oracle__create_bitmap_index__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE BITMAP INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordBitmap "BITMAP"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// Oracle `CREATE INDEX idx ON t (col) INDEXTYPE IS schema.type` domain index
#[test]
fn oracle__create_index__domain__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx ON t (col) INDEXTYPE IS myschema.myindextype",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (OracleIndextypeClause
    (Whitespace " ")
    (KeywordIndextype "INDEXTYPE")
    (Whitespace " ")
    (KeywordIs "IS")
    (DotExpression
      (Whitespace " ")
      (Identifier "myschema")
      (Dot ".")
      (Identifier "myindextype"))))"#
  );
}

/// Oracle `CREATE INDEX idx ON t (col) ANNOTATIONS (...)` index annotations
#[test]
fn oracle__create_index_annotations__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx ON t (col) ANNOTATIONS (Primary_Key)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (OracleAnnotationsClause
    (Whitespace " ")
    (KeywordAnnotations "ANNOTATIONS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "Primary_Key")
    (RParen ")")))"#
  );
}
