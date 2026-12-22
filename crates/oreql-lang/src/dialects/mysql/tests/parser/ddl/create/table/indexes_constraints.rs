use super::*;

/// MySQL CREATE TABLE with FULLTEXT INDEX inline constraint
#[test]
fn mysql__create_table__fulltext_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (body TEXT, FULLTEXT INDEX idx (body))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "body")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (Comma ",")
  (IndexDefinition
    (Whitespace " ")
    (KeywordFulltext "FULLTEXT")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "body"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// MySQL CREATE TABLE with SPATIAL INDEX inline constraint
#[test]
fn mysql__create_table__spatial_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (loc GEOMETRY, SPATIAL INDEX idx (loc))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "loc")
    (DataType
      (Whitespace " ")
      (KeywordGeometry "GEOMETRY")))
  (Comma ",")
  (IndexDefinition
    (Whitespace " ")
    (KeywordSpatial "SPATIAL")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "loc"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// MySQL FOREIGN KEY ... REFERENCES ... MATCH FULL
#[test]
fn mysql__create_table__fk_match_full__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT, fk INT, FOREIGN KEY (fk) REFERENCES other(id) MATCH FULL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "fk")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "fk"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "other")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (FkMatchClause
        (Whitespace " ")
        (KeywordMatch "MATCH")
        (Whitespace " ")
        (KeywordFull "FULL"))))
  (RParen ")"))"#
  );
}

/// MySQL INDEX idx (col) USING BTREE inside CREATE TABLE
#[test]
fn mysql__create_table__index_using_btree__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT, INDEX idx (id) USING BTREE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (IndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")")
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "BTREE"))
  (RParen ")"))"#
  );
}
