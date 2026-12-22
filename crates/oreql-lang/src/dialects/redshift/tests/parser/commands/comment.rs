use super::*;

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
