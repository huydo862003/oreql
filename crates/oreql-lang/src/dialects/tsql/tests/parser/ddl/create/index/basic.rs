use super::*;

/// T-SQL CREATE INDEX basic
#[test]
fn tsql__create_index__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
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

/// T-SQL CREATE UNIQUE NONCLUSTERED INDEX with INCLUDE
#[test]
fn tsql__create_index__unique_nonclustered_include__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE UNIQUE NONCLUSTERED INDEX idx ON t (col ASC) INCLUDE (extra)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED"))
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
    (Identifier "col")
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (RParen ")")
  (Whitespace " ")
  (KeywordInclude "INCLUDE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "extra")
  (RParen ")"))"#
  );
}

/// T-SQL CREATE INDEX WITH (ONLINE = ON) option
#[test]
fn tsql__create_index__with_online__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE INDEX idx ON t (col) WITH (ONLINE = ON)",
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
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordOnline "ONLINE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}

/// T-SQL CREATE INDEX WITH RESUMABLE and MAX_DURATION
#[test]
fn tsql__create_index__with_resumable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE INDEX idx ON t (col) WITH (RESUMABLE = ON, MAX_DURATION = 60)",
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
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "RESUMABLE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "MAX_DURATION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "60")))
    (RParen ")")))"#
  );
}

/// T-SQL CREATE XML INDEX (parsed as CreateObjectStatement with XML data type keyword)
#[test]
fn tsql__create_index__xml__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE XML INDEX idx ON t (col)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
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
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// T-SQL CREATE CLUSTERED COLUMNSTORE INDEX
#[test]
fn tsql__create_index__clustered_columnstore__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CLUSTERED COLUMNSTORE INDEX idx ON t",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordClustered "CLUSTERED")
    (Whitespace " ")
    (KeywordColumnstore "COLUMNSTORE"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// T-SQL CREATE INDEX WITH XML_COMPRESSION
#[test]
fn tsql__create_index__xml_compression__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE INDEX idx ON t (col) WITH (XML_COMPRESSION = ON)",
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
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "XML_COMPRESSION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}

/// T-SQL CREATE INDEX WITH STATISTICS_INCREMENTAL
#[test]
fn tsql__create_index__statistics_incremental__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE INDEX idx ON t (col) WITH (STATISTICS_INCREMENTAL = ON)",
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
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "STATISTICS_INCREMENTAL")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}

/// T-SQL CREATE SPATIAL INDEX with USING and BOUNDING_BOX
#[test]
fn tsql__create_spatial_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SPATIAL INDEX idx ON t (geom) USING GEOMETRY_GRID WITH (BOUNDING_BOX = (0, 0, 100, 100))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordSpatial "SPATIAL"))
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
    (Identifier "geom"))
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "GEOMETRY_GRID")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "BOUNDING_BOX")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "0"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))
        (RParen ")")))
    (RParen ")")))"#
  );
}
