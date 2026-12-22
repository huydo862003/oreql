use super::*;

/// Redshift CREATE PROCEDURE basic with LANGUAGE before AS
#[test]
fn redshift__create_procedure__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE PROCEDURE sp_p(a INT) LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "sp_p")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN END $$"))"#
  );
}

/// Redshift CREATE OR REPLACE PROCEDURE with IN parameter
#[test]
fn redshift__create_procedure__in_param__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE PROCEDURE sp_p(IN a INT) LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "sp_p")
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN END $$"))"#
  );
}

/// Redshift DROP PROCEDURE IF EXISTS sp_p(arg_type)
#[test]
fn redshift__drop_procedure__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP PROCEDURE IF EXISTS sp_p(INT)",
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
  (Identifier "sp_p")
  (LParen "(")
  (KeywordInt "INT")
  (RParen ")"))"#
  );
}

/// Redshift CREATE PROCEDURE with INOUT parameter mode
#[test]
fn redshift__create_procedure__inout_param__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE PROCEDURE sp_p(INOUT a INT) LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "sp_p")
  (LParen "(")
  (ColumnDefinition
    (KeywordInout "INOUT")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN END $$"))"#
  );
}

/// Redshift CREATE PROCEDURE with refcursor parameter type
#[test]
fn redshift__create_procedure__refcursor__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE PROCEDURE sp_p(INOUT cur refcursor) LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "sp_p")
  (LParen "(")
  (ColumnDefinition
    (KeywordInout "INOUT")
    (Whitespace " ")
    (Identifier "cur")
    (DataType
      (Whitespace " ")
      (Identifier "refcursor")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN END $$"))"#
  );
}

/// Redshift `CREATE PROCEDURE p() NONATOMIC LANGUAGE plpgsql AS $$ ... $$` NONATOMIC option
#[test]
fn redshift__create_procedure__nonatomic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE PROCEDURE p() NONATOMIC LANGUAGE plpgsql AS $$BEGIN END$$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordNonatomic "NONATOMIC")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$BEGIN END$$"))"#
  );
}
