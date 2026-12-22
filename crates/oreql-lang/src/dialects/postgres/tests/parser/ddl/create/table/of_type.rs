use super::*;

#[test]
fn postgres__create_table__of_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t OF my_type",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "my_type")))"#
  );
}

#[test]
fn postgres__create_table__of_type_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t OF myschema.mytype",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (DotExpression
      (Whitespace " ")
      (Identifier "myschema")
      (Dot ".")
      (Identifier "mytype"))))"#
  );
}

#[test]
fn postgres__create_table__of_type_with_pk__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t OF mytype (PRIMARY KEY (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "mytype"))
  (Whitespace " ")
  (LParen "(")
  (PrimaryKeyConstraint
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")"))
  (RParen ")"))"#
  );
}
