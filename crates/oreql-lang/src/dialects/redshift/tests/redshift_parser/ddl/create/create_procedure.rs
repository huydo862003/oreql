use super::*;

#[test]
fn redshift__create_procedure__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE PROCEDURE my_proc(IN a INTEGER) LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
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

#[test]
fn redshift__create_procedure__no_args__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE PROCEDURE my_proc() LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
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

#[test]
fn redshift__create_procedure__security_definer__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE PROCEDURE my_proc(IN a INTEGER) LANGUAGE plpgsql SECURITY DEFINER AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (KeywordDefiner "DEFINER")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN END $$"))"#
  );
}

#[test]
fn redshift__create_procedure__out_param__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE PROCEDURE my_proc(OUT a INTEGER) LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (ColumnDefinition
    (KeywordOut "OUT")
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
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
