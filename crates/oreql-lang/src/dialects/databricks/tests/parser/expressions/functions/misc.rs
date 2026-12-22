use super::*;

/// Databricks TO_NUMBER(str, fmt): format-driven numeric parse
#[test]
fn databricks__to_number__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TO_NUMBER('12.34', '99.99')",
    r#"(CallExpression
  (Identifier "TO_NUMBER")
  (LParen "(")
  (StringLiteral
    (String "'12.34'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'99.99'"))
  (RParen ")"))"#
  );
}

/// Databricks TO_CHAR(val, fmt): format-driven string conversion
#[test]
fn databricks__to_char__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TO_CHAR(1234.56, '$9,999.99')",
    r#"(CallExpression
  (Identifier "TO_CHAR")
  (LParen "(")
  (NumberLiteral
    (Number "1234.56"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$9,999.99'"))
  (RParen ")"))"#
  );
}

/// Databricks TO_BINARY(str): binary conversion
#[test]
fn databricks__to_binary__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TO_BINARY(str)",
    r#"(CallExpression
  (Identifier "TO_BINARY")
  (LParen "(")
  (Identifier "str")
  (RParen ")"))"#
  );
}

/// Databricks PARSE_JSON(str): JSON to VARIANT
#[test]
fn databricks__parse_json__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "PARSE_JSON(col)",
    r#"(CallExpression
  (Identifier "PARSE_JSON")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Databricks VARIANT_GET(v, path, type): typed extraction from VARIANT
#[test]
fn databricks__variant_get__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "VARIANT_GET(v, '$.name', 'string')",
    r#"(CallExpression
  (Identifier "VARIANT_GET")
  (LParen "(")
  (Identifier "v")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'string'"))
  (RParen ")"))"#
  );
}

/// Databricks IS_VARIANT_NULL(v): VARIANT null check
#[test]
fn databricks__is_variant_null__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "IS_VARIANT_NULL(v)",
    r#"(CallExpression
  (Identifier "IS_VARIANT_NULL")
  (LParen "(")
  (Identifier "v")
  (RParen ")"))"#
  );
}

/// Databricks SCHEMA_OF_VARIANT(v): infer schema from VARIANT
#[test]
fn databricks__schema_of_variant__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "SCHEMA_OF_VARIANT(v)",
    r#"(CallExpression
  (Identifier "SCHEMA_OF_VARIANT")
  (LParen "(")
  (Identifier "v")
  (RParen ")"))"#
  );
}

/// Databricks COLLECT_SET(expr): distinct values aggregate
#[test]
fn databricks__collect_set__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "COLLECT_SET(col)",
    r#"(CallExpression
  (Identifier "COLLECT_SET")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Databricks CORR(y, x): correlation aggregate
#[test]
fn databricks__corr__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "CORR(y, x)",
    r#"(CallExpression
  (Identifier "CORR")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// Databricks REGR_SLOPE(y, x): linear regression aggregate
#[test]
fn databricks__regr_slope__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "REGR_SLOPE(y, x)",
    r#"(CallExpression
  (Identifier "REGR_SLOPE")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// Databricks AI_QUERY(endpoint, request): AI query function
#[test]
fn databricks__ai_query__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "AI_QUERY('endpoint', request)",
    r#"(CallExpression
  (Identifier "AI_QUERY")
  (LParen "(")
  (StringLiteral
    (String "'endpoint'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "request")
  (RParen ")"))"#
  );
}

/// Databricks VECTOR_COSINE_SIMILARITY(v1, v2): cosine similarity
#[test]
fn databricks__vector_cosine_similarity__basic__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "VECTOR_COSINE_SIMILARITY(v1, v2)",
    r#"(CallExpression
  (Identifier "VECTOR_COSINE_SIMILARITY")
  (LParen "(")
  (Identifier "v1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "v2")
  (RParen ")"))"#
  );
}

/// Databricks INPUT_FILE_NAME(): file path metadata function
#[test]
fn databricks__input_file_name__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "INPUT_FILE_NAME()",
    r#"(CallExpression
  (Identifier "INPUT_FILE_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// Databricks SPARK_PARTITION_ID(): partition metadata function
#[test]
fn databricks__spark_partition_id__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "SPARK_PARTITION_ID()",
    r#"(CallExpression
  (Identifier "SPARK_PARTITION_ID")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// Databricks FROM_JSON(str, schema) / TO_JSON serialization functions
#[test]
fn databricks__from_json_to_json__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "FROM_JSON(col, 'struct<id:int>')",
    r#"(CallExpression
  (Identifier "FROM_JSON")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'struct<id:int>'"))
  (RParen ")"))"#
  );
}

/// Databricks INLINE(array_of_structs): lateral explode array of structs
#[test]
fn databricks__inline__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "INLINE(arr)",
    r#"(CallExpression
  (Identifier "INLINE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// Databricks POSEXPLODE(array): explode with position index
#[test]
fn databricks__posexplode__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "POSEXPLODE(arr)",
    r#"(CallExpression
  (Identifier "POSEXPLODE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// Databricks STACK(n, v1, v2, ...): generate n-row result from values
#[test]
fn databricks__stack__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "STACK(2, 'a', 1, 'b', 2)",
    r#"(CallExpression
  (Identifier "STACK")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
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

/// Databricks H3_LONGLATASH3(lng, lat, res): H3 geospatial index
#[test]
fn databricks__h3_longlatash3__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "H3_LONGLATASH3(37.5, -122.0, 5)",
    r#"(CallExpression
  (Identifier "H3_LONGLATASH3")
  (LParen "(")
  (NumberLiteral
    (Number "37.5"))
  (Comma ",")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (Minus "-"))
    (NumberLiteral
      (Number "122.0")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

/// Databricks TRY_CAST(expr AS type): safe cast that returns NULL on failure
#[test]
fn databricks__expr__try_cast__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TRY_CAST(col AS INT)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Databricks TYPEOF(expr): returns the type name of the expression
#[test]
fn databricks__expr__typeof__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TYPEOF(col)",
    r#"(CallExpression
  (Identifier "TYPEOF")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Databricks COLLATE(expr, collation) explicit collation: parsed as CallExpression
#[test]
fn databricks__expr__collate_function__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "COLLATE(name, 'und:ci')",
    r#"(CallExpression
  (KeywordCollate "COLLATE")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'und:ci'"))
  (RParen ")"))"#
  );
}

/// Databricks DECODE(expr, s1, r1, default) Oracle-style decode: parsed as CallExpression
#[test]
fn databricks__expr__decode__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "DECODE(col, 1, 'one', 'other')",
    r#"(CallExpression
  (Identifier "DECODE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'one'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'other'"))
  (RParen ")"))"#
  );
}

/// Databricks GROUPING_ID(expr1, expr2) grouping combination ID: parsed as CallExpression
#[test]
fn databricks__expr__grouping_id__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "GROUPING_ID(a, b)",
    r#"(CallExpression
  (Identifier "GROUPING_ID")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// Databricks MATCH_NUMBER() row pattern navigation: parsed as CallExpression
#[test]
fn databricks__expr__match_number__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "MATCH_NUMBER()",
    r#"(CallExpression
  (Identifier "MATCH_NUMBER")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// Databricks CLASSIFIER() row pattern classifier: parsed as CallExpression
#[test]
fn databricks__expr__classifier__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "CLASSIFIER()",
    r#"(CallExpression
  (Identifier "CLASSIFIER")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// Databricks TABLE_CHANGES(table, startVersion) change data feed TVF: parsed as CallExpression
#[test]
fn databricks__expr__table_changes__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TABLE_CHANGES('my_table', 0)",
    r#"(CallExpression
  (Identifier "TABLE_CHANGES")
  (LParen "(")
  (StringLiteral
    (String "'my_table'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// Databricks SESSION_WINDOW(ts, gap) streaming window function: parsed as CallExpression
#[test]
fn databricks__expr__session_window__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "SESSION_WINDOW(ts, '5 minutes')",
    r#"(CallExpression
  (Identifier "SESSION_WINDOW")
  (LParen "(")
  (Identifier "ts")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'5 minutes'"))
  (RParen ")"))"#
  );
}

/// Databricks READ_FILES(path) streaming source TVF: parsed as CallExpression
#[test]
fn databricks__expr__read_files__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "READ_FILES('/data/path')",
    r#"(CallExpression
  (Identifier "READ_FILES")
  (LParen "(")
  (StringLiteral
    (String "'/data/path'"))
  (RParen ")"))"#
  );
}

/// Databricks HTTP_REQUEST external HTTP call function: parsed as CallExpression
#[test]
fn databricks__expr__http_request__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "HTTP_REQUEST('https://example.com/api', 'GET')",
    r#"(CallExpression
  (Identifier "HTTP_REQUEST")
  (LParen "(")
  (StringLiteral
    (String "'https://example.com/api'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'GET'"))
  (RParen ")"))"#
  );
}

/// Databricks REMOTE_QUERY Lakehouse Federation remote query: parsed as CallExpression
#[test]
fn databricks__expr__remote_query__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "REMOTE_QUERY('conn', 'SELECT 1')",
    r#"(CallExpression
  (Identifier "REMOTE_QUERY")
  (LParen "(")
  (StringLiteral
    (String "'conn'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT 1'"))
  (RParen ")"))"#
  );
}

/// Databricks CLOUD_FILES_STATE(dir) cloud file state TVF: parsed as CallExpression
#[test]
fn databricks__expr__cloud_files_state__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "CLOUD_FILES_STATE('/data/')",
    r#"(CallExpression
  (Identifier "CLOUD_FILES_STATE")
  (LParen "(")
  (StringLiteral
    (String "'/data/'"))
  (RParen ")"))"#
  );
}

/// Databricks COUNTER_DIFF(val) OVER (...) monotonically increasing counter difference
#[test]
fn databricks__expr__counter_diff__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "COUNTER_DIFF(val) OVER (ORDER BY ts)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "COUNTER_DIFF")
    (LParen "(")
    (Identifier "val")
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
        (Identifier "ts")))
    (RParen ")")))"#
  );
}

/// Databricks TO_DATE date/time parsing function: parsed as CallExpression
#[test]
fn databricks__expr__to_date__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TO_DATE('2024-01-01', 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

/// Databricks TO_VARIANT_OBJECT VARIANT conversion: parsed as CallExpression
#[test]
fn databricks__expr__to_variant_object__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "TO_VARIANT_OBJECT(col)",
    r#"(CallExpression
  (Identifier "TO_VARIANT_OBJECT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Databricks HLL_SKETCH_AGG HyperLogLog aggregate: parsed as CallExpression
#[test]
fn databricks__expr__hll_sketch_agg__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "HLL_SKETCH_AGG(col)",
    r#"(CallExpression
  (Identifier "HLL_SKETCH_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Databricks HISTOGRAM_NUMERIC aggregate: parsed as CallExpression
#[test]
fn databricks__expr__histogram_numeric__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "HISTOGRAM_NUMERIC(col, 10)",
    r#"(CallExpression
  (Identifier "HISTOGRAM_NUMERIC")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}
