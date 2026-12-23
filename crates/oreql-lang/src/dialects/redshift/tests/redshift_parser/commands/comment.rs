use super::*;

#[test]
fn redshift__comment_on__table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON TABLE t IS 'my table'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my table'")))"#
  );
}

#[test]
fn redshift__comment_on__column__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON COLUMN t.id IS 'primary key'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (DotExpression
    (Whitespace " ")
    (Identifier "t")
    (Dot ".")
    (Identifier "id"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'primary key'")))"#
  );
}

#[test]
fn redshift__comment_on__schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON SCHEMA myschema IS 'my schema'",
    r#"(CommentSchemaStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my schema'")))"#
  );
}

#[test]
fn redshift__comment_on__view__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON VIEW v IS 'my view'",
    r#"(CommentViewStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my view'")))"#
  );
}

#[test]
fn redshift__comment_on__function__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON FUNCTION myfunc IS 'my function'",
    r#"(CommentFunctionStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myfunc")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my function'")))"#
  );
}

#[test]
fn redshift__comment_on__database__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON DATABASE mydb IS 'my db'",
    r#"(CommentDatabaseStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my db'")))"#
  );
}

#[test]
fn redshift__comment_on__materialized_view__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON MATERIALIZED VIEW mv IS 'my mv'",
    r#"(CommentViewStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my mv'")))"#
  );
}

#[test]
fn redshift__comment_on__procedure__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMENT ON PROCEDURE myproc IS 'my proc'",
    r#"(CommentProcedureStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "myproc")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my proc'")))"#
  );
}
