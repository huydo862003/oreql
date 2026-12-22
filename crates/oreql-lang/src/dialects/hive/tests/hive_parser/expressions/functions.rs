use super::*;

#[test]
fn hive__expression__extract__should_parse() {
  assert_expression!(
    HiveDialect,
    "EXTRACT(YEAR FROM dt)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "dt"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__trim__should_parse() {
  assert_expression!(
    HiveDialect,
    "TRIM(' hello ')",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (StringLiteral
      (String "' hello '")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__substring__should_parse() {
  assert_expression!(
    HiveDialect,
    "SUBSTRING(col, 1, 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "col")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__array_literal__should_parse() {
  assert_expression!(
    HiveDialect,
    "ARRAY(1, 2, 3)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__map_literal__should_parse() {
  assert_expression!(
    HiveDialect,
    "MAP('a', 1, 'b', 2)",
    r#"(MapExpression
  (KeywordMap "MAP")
  (LParen "(")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__struct_literal__should_parse() {
  assert_expression!(
    HiveDialect,
    "STRUCT(1, 'x')",
    r#"(StructExpression
  (KeywordStruct "STRUCT")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'x'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__window_function__should_parse() {
  assert_expression!(
    HiveDialect,
    "ROW_NUMBER() OVER (PARTITION BY dept ORDER BY salary DESC)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "ROW_NUMBER")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "salary")
        (OrderByQualifier
          (Whitespace " ")
          (KeywordDesc "DESC"))))
    (RParen ")")))"#
  );
}

#[test]
fn hive__expression__not_rlike__should_parse() {
  assert_expression!(
    HiveDialect,
    "col NOT RLIKE '^[a-z]+'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]+'")))"#
  );
}
