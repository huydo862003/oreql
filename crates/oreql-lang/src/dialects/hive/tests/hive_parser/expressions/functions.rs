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

#[test]
fn hive__expression__concat__should_parse() {
  assert_expression!(
    HiveDialect,
    "CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__coalesce__should_parse() {
  assert_expression!(
    HiveDialect,
    "COALESCE(a, b, NULL)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__explode__should_parse() {
  assert_expression!(
    HiveDialect,
    "EXPLODE(arr)",
    r#"(CallExpression
  (Identifier "EXPLODE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__size__should_parse() {
  assert_expression!(
    HiveDialect,
    "SIZE(arr)",
    r#"(CallExpression
  (Identifier "SIZE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

#[test]
fn hive__expression__percentile__should_parse() {
  assert_expression!(
    HiveDialect,
    "PERCENTILE(score, 0.9)",
    r#"(CallExpression
  (Identifier "PERCENTILE")
  (LParen "(")
  (Identifier "score")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.9"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__greatest__should_parse() {
  assert_expression!(
    HiveDialect,
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn hive__least__should_parse() {
  assert_expression!(
    HiveDialect,
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn hive__length__should_parse() {
  assert_expression!(
    HiveDialect,
    "LENGTH(col)",
    r#"(CallExpression
  (Identifier "LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__round__should_parse() {
  assert_expression!(
    HiveDialect,
    "ROUND(x, 2)",
    r#"(CallExpression
  (Identifier "ROUND")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__abs__should_parse() {
  assert_expression!(
    HiveDialect,
    "ABS(x)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn hive__floor__should_parse() {
  assert_expression!(
    HiveDialect,
    "FLOOR(x)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn hive__ceil__should_parse() {
  assert_expression!(
    HiveDialect,
    "CEIL(x)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn hive__power__should_parse() {
  assert_expression!(
    HiveDialect,
    "POWER(x, 2)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__sqrt__should_parse() {
  assert_expression!(
    HiveDialect,
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn hive__count_distinct__should_parse() {
  assert_expression!(
    HiveDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__concat_func__should_parse() {
  assert_expression!(
    HiveDialect,
    "CONCAT(a, b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
#[test]
fn hive__nvl__should_parse() {
  assert_expression!(
    HiveDialect,
    "NVL(a, 0)",
    r#"(CallExpression
  (Identifier "NVL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
#[test]
fn hive__if_func__should_parse() {
  assert_expression!(
    HiveDialect,
    "IF(a > 0, 'pos', 'neg')",
    r#"(CallExpression
  (KeywordIf "IF")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'pos'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'neg'"))
  (RParen ")"))"#
  );
}
#[test]
fn hive__split__should_parse() {
  assert_expression!(
    HiveDialect,
    "SPLIT(col, ',')",
    r#"(CallExpression
  (Identifier "SPLIT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#
  );
}
#[test]
fn hive__size__should_parse() {
  assert_expression!(
    HiveDialect,
    "SIZE(arr)",
    r#"(CallExpression
  (Identifier "SIZE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

#[test]
fn hive__filter_over__should_parse() {
  assert_expression!(
    HiveDialect,
    "SUM(x) FILTER (WHERE x > 0) OVER ()",
    r#"(WindowCallExpression
  (FilterExpression
    (CallExpression
      (Identifier "SUM")
      (LParen "(")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (LParen "(")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn hive__nullif__should_parse() {
  assert_expression!(
    HiveDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__coalesce_null__should_parse() {
  assert_expression!(
    HiveDialect,
    "COALESCE(NULL, a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (NullLiteral
    (KeywordNull "NULL"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn hive__current_date__should_parse() {
  assert_expression!(
    HiveDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn hive__unix_timestamp__should_parse() {
  assert_expression!(
    HiveDialect,
    "UNIX_TIMESTAMP()",
    r#"(CallExpression
  (Identifier "UNIX_TIMESTAMP")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn hive__get_json_object__should_parse() {
  assert_expression!(
    HiveDialect,
    "GET_JSON_OBJECT(col, '$.key')",
    r#"(CallExpression
  (Identifier "GET_JSON_OBJECT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.key'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__json_tuple__should_parse() {
  assert_expression!(
    HiveDialect,
    "JSON_TUPLE(col, 'a', 'b')",
    r#"(CallExpression
  (Identifier "JSON_TUPLE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__collect_list__should_parse() {
  assert_expression!(
    HiveDialect,
    "COLLECT_LIST(col)",
    r#"(CallExpression
  (Identifier "COLLECT_LIST")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__collect_set__should_parse() {
  assert_expression!(
    HiveDialect,
    "COLLECT_SET(col)",
    r#"(CallExpression
  (Identifier "COLLECT_SET")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__lpad__should_parse() {
  assert_expression!(
    HiveDialect,
    "LPAD(col, 10, '0')",
    r#"(CallExpression
  (Identifier "LPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__rpad__should_parse() {
  assert_expression!(
    HiveDialect,
    "RPAD(col, 10, ' ')",
    r#"(CallExpression
  (Identifier "RPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__repeat__should_parse() {
  assert_expression!(
    HiveDialect,
    "REPEAT('x', 5)",
    r#"(CallExpression
  (Identifier "REPEAT")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__locate__should_parse() {
  assert_expression!(
    HiveDialect,
    "LOCATE('x', col)",
    r#"(CallExpression
  (Identifier "LOCATE")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__substr__should_parse() {
  assert_expression!(
    HiveDialect,
    "SUBSTR(col, 1, 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTR")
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
fn hive__date_format__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATE_FORMAT(d, '%Y-%m')",
    r#"(CallExpression
  (Identifier "DATE_FORMAT")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'%Y-%m'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__date_add__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATE_ADD(d, 7)",
    r#"(CallExpression
  (Identifier "DATE_ADD")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "7"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__datediff__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATEDIFF(d1, d2)",
    r#"(CallExpression
  (Identifier "DATEDIFF")
  (LParen "(")
  (Identifier "d1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "d2")
  (RParen ")"))"#
  );
}

#[test]
fn hive__extract__should_parse() {
  assert_expression!(
    HiveDialect,
    "EXTRACT(YEAR FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__lag__should_parse() {
  assert_expression!(
    HiveDialect,
    "LAG(sal, 1) OVER (ORDER BY hire_date)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LAG")
    (LParen "(")
    (Identifier "sal")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "hire_date")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__lead__should_parse() {
  assert_expression!(
    HiveDialect,
    "LEAD(sal, 1) OVER (ORDER BY hire_date)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LEAD")
    (LParen "(")
    (Identifier "sal")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "hire_date")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__first_value__should_parse() {
  assert_expression!(
    HiveDialect,
    "FIRST_VALUE(col) OVER (PARTITION BY grp ORDER BY ord)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "FIRST_VALUE")
    (LParen "(")
    (Identifier "col")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "grp"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "ord")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__nth_value__should_parse() {
  assert_expression!(
    HiveDialect,
    "NTH_VALUE(col, 2) OVER (ORDER BY ord)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "NTH_VALUE")
    (LParen "(")
    (Identifier "col")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "ord")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__last_value__should_parse() {
  assert_expression!(
    HiveDialect,
    "LAST_VALUE(col) OVER (PARTITION BY grp ORDER BY ord)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "LAST_VALUE")
    (LParen "(")
    (Identifier "col")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "grp"))
    (OrderByClause
      (Whitespace " ")
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "ord")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__range_between__should_parse() {
  assert_expression!(
    HiveDialect,
    "SUM(x) OVER (PARTITION BY dept ORDER BY sal RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "SUM")
    (LParen "(")
    (Identifier "x")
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
        (Identifier "sal")))
    (WindowFrame
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordUnbounded "UNBOUNDED")
        (Whitespace " ")
        (KeywordPreceding "PRECEDING"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordCurrentRow "CURRENT ROW")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__cume_dist__should_parse() {
  assert_expression!(
    HiveDialect,
    "CUME_DIST() OVER (ORDER BY sal)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "CUME_DIST")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "sal")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__percent_rank__should_parse() {
  assert_expression!(
    HiveDialect,
    "PERCENT_RANK() OVER (ORDER BY sal)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "PERCENT_RANK")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "sal")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__stddev__should_parse() {
  assert_expression!(
    HiveDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn hive__variance__should_parse() {
  assert_expression!(
    HiveDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn hive__percentile_cont__should_parse() {
  assert_expression!(
    HiveDialect,
    "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "PERCENTILE_CONT")
    (LParen "(")
    (NumberLiteral
      (Number "0.5"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "salary")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__md5__should_parse() {
  assert_expression!(
    HiveDialect,
    "MD5('hello')",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__trim_both__should_parse() {
  assert_expression!(
    HiveDialect,
    "TRIM(BOTH ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordBoth "BOTH")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__trim_leading__should_parse() {
  assert_expression!(
    HiveDialect,
    "TRIM(LEADING ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordLeading "LEADING")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__trim_trailing__should_parse() {
  assert_expression!(
    HiveDialect,
    "TRIM(TRAILING ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordTrailing "TRAILING")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__substring_from_for__should_parse() {
  assert_expression!(
    HiveDialect,
    "SUBSTRING(str FROM 1 FOR 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "str")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__timestampadd__should_parse() {
  assert_expression!(
    HiveDialect,
    "TIMESTAMPADD(MONTH, 1, NOW())",
    r#"(CallExpression
  (Identifier "TIMESTAMPADD")
  (LParen "(")
  (Identifier "MONTH")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "NOW")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__timestampdiff__should_parse() {
  assert_expression!(
    HiveDialect,
    "TIMESTAMPDIFF(DAY, start_date, end_date)",
    r#"(CallExpression
  (Identifier "TIMESTAMPDIFF")
  (LParen "(")
  (Identifier "DAY")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_date")
  (Comma ",")
  (Whitespace " ")
  (Identifier "end_date")
  (RParen ")"))"#
  );
}

#[test]
fn hive__str_to_date__should_parse() {
  assert_expression!(
    HiveDialect,
    "STR_TO_DATE('2024-01-01', '%Y-%m-%d')",
    r#"(CallExpression
  (Identifier "STR_TO_DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'%Y-%m-%d'"))
  (RParen ")"))"#
  );
}
