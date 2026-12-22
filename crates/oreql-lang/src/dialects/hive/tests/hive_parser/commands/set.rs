use super::*;

#[test]
fn hive__set__numeric_value__should_parse() {
  assert_tree!(
    HiveDialect,
    "SET mapreduce.job.reduces=10",
    r#"(SetStatement
  (KeywordSet "SET")
  (DotExpression
    (Whitespace " ")
    (Identifier "mapreduce")
    (Dot ".")
    (Identifier "job")
    (Dot ".")
    (Identifier "reduces"))
  (Eq "=")
  (NumberLiteral
    (Number "10")))"#
  );
}

#[test]
fn hive__set__read_property__should_parse() {
  assert_tree!(
    HiveDialect,
    "SET hive.exec.parallel",
    r#"(SetStatement
  (KeywordSet "SET")
  (DotExpression
    (Whitespace " ")
    (Identifier "hive")
    (Dot ".")
    (Identifier "exec")
    (Dot ".")
    (Identifier "parallel")))"#
  );
}

#[test]
fn hive__set__key_value__should_parse() {
  assert_tree!(
    HiveDialect,
    "SET hive.exec.parallel=true",
    r#"(SetStatement
  (KeywordSet "SET")
  (DotExpression
    (Whitespace " ")
    (Identifier "hive")
    (Dot ".")
    (Identifier "exec")
    (Dot ".")
    (Identifier "parallel"))
  (Eq "=")
  (BooleanLiteral
    (KeywordTrue "true")))"#
  );
}
