use super::*;

#[test]
fn redshift__truncate__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__truncate__without_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "TRUNCATE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__truncate__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "TRUNCATE TABLE myschema.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn redshift__truncate__restart_identity__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "TRUNCATE TABLE t RESTART IDENTITY",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordRestart "RESTART")
  (Whitespace " ")
  (KeywordIdentity "IDENTITY"))"#
  );
}

#[test]
fn redshift__truncate__continue_identity__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "TRUNCATE TABLE t CONTINUE IDENTITY",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordContinue "CONTINUE")
  (Whitespace " ")
  (KeywordIdentity "IDENTITY"))"#
  );
}

#[test]
fn redshift__truncate__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "TRUNCATE TABLE t CASCADE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
