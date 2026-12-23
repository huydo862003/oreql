use super::*;

#[test]
fn redshift__drop_procedure__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP PROCEDURE p()",
    r#"(DropProcedureWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__drop_procedure__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP PROCEDURE IF EXISTS p()",
    r#"(DropProcedureWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__drop_procedure__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP PROCEDURE p() CASCADE",
    r#"(DropProcedureWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn redshift__drop_procedure__restrict__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP PROCEDURE p() RESTRICT",
    r#"(DropProcedureWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}
