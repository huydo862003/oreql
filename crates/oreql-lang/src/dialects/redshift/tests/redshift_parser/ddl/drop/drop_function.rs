use super::*;

#[test]
fn redshift__drop_function__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP FUNCTION f(INT)",
    r#"(DropFunctionWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordInt "INT")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__drop_function__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP FUNCTION IF EXISTS f(INT)",
    r#"(DropFunctionWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordInt "INT")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__drop_function__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP FUNCTION f(INT) CASCADE",
    r#"(DropFunctionWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordInt "INT")
  (RParen ")")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn redshift__drop_function__multi_params__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP FUNCTION f(INT, VARCHAR)",
    r#"(DropFunctionWithParamsStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordInt "INT")
  (Comma ",")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (RParen ")"))"#
  );
}
