use super::*;

/// BigQuery ML.PREDICT(MODEL model_name, (SELECT ...)): dotted function call with MODEL prefix arg
#[test]
fn bigquery__ml_predict__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT ML.PREDICT(MODEL myproject.mymodel, (SELECT * FROM t))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "ML")
          (Dot ".")
          (Identifier "PREDICT"))
        (LParen "(")
        (UnaryExpression
          (Operator
            (KeywordModel "MODEL"))
          (DotExpression
            (Whitespace " ")
            (Identifier "myproject")
            (Dot ".")
            (Identifier "mymodel")))
        (Comma ",")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (StarExpression
                  (Whitespace " ")
                  (Star "*"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))
        (RParen ")")))))"#
  );
}

/// BigQuery VECTOR_SEARCH(TABLE t, col, query, named_arg => val): TABLE prefix arg and named args with =>
#[test]
fn bigquery__vector_search__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT VECTOR_SEARCH(TABLE mytable, 'col', (SELECT * FROM q), top_k => 5)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "VECTOR_SEARCH")
        (LParen "(")
        (UnaryExpression
          (Operator
            (KeywordTable "TABLE"))
          (Whitespace " ")
          (Identifier "mytable"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'col'"))
        (Comma ",")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (StarExpression
                  (Whitespace " ")
                  (Star "*"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "q"))))
          (RParen ")"))
        (Comma ",")
        (LambdaExpression
          (Whitespace " ")
          (Identifier "top_k")
          (Whitespace " ")
          (FatArrow "=>")
          (NumberLiteral
            (Whitespace " ")
            (Number "5")))
        (RParen ")")))))"#
  );
}

/// BigQuery AI.GENERATE_TEXT(named_arg => val, ...): dotted function call with => named args
#[test]
fn bigquery__ai_generate_text__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT AI.GENERATE_TEXT(model => 'gemini', prompt => 'hello')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "AI")
          (Dot ".")
          (Identifier "GENERATE_TEXT"))
        (LParen "(")
        (LambdaExpression
          (UnaryExpression
            (Operator
              (KeywordModel "model")))
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'gemini'")))
        (Comma ",")
        (LambdaExpression
          (Whitespace " ")
          (Identifier "prompt")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'hello'")))
        (RParen ")")))))"#
  );
}

/// BigQuery LAX_BOOL(json) lax JSON extraction
#[test]
fn bigquery__lax_bool__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "LAX_BOOL(col)",
    r#"(CallExpression
  (Identifier "LAX_BOOL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery LAX_INT64(json) lax JSON extraction
#[test]
fn bigquery__lax_int64__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "LAX_INT64(col)",
    r#"(CallExpression
  (Identifier "LAX_INT64")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery LAX_STRING(json) lax JSON extraction
#[test]
fn bigquery__lax_string__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "LAX_STRING(col)",
    r#"(CallExpression
  (Identifier "LAX_STRING")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery SAFE_DIVIDE(x, y) NULL-on-zero-divide (function form)
#[test]
fn bigquery__safe_divide_fn__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE_DIVIDE(x, y)",
    r#"(CallExpression
  (Identifier "SAFE_DIVIDE")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

/// BigQuery SAFE_ADD(x, y) NULL-on-overflow
#[test]
fn bigquery__safe_add__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE_ADD(x, y)",
    r#"(CallExpression
  (Identifier "SAFE_ADD")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

/// BigQuery SAFE_SUBTRACT(x, y) NULL-on-overflow
#[test]
fn bigquery__safe_subtract__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE_SUBTRACT(x, y)",
    r#"(CallExpression
  (Identifier "SAFE_SUBTRACT")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

/// BigQuery SAFE_MULTIPLY(x, y) NULL-on-overflow
#[test]
fn bigquery__safe_multiply__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE_MULTIPLY(x, y)",
    r#"(CallExpression
  (Identifier "SAFE_MULTIPLY")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

/// BigQuery SAFE_NEGATE(x) NULL-on-overflow
#[test]
fn bigquery__safe_negate__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE_NEGATE(x)",
    r#"(CallExpression
  (Identifier "SAFE_NEGATE")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// BigQuery FARM_FINGERPRINT(value) fingerprint function
#[test]
fn bigquery__farm_fingerprint__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "FARM_FINGERPRINT(col)",
    r#"(CallExpression
  (Identifier "FARM_FINGERPRINT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery DATE_BUCKET(date, bucket) time-bucket function
#[test]
fn bigquery__date_bucket__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "DATE_BUCKET(dt, INTERVAL 7 DAY)",
    r#"(CallExpression
  (Identifier "DATE_BUCKET")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (IntervalLiteral
    (Whitespace " ")
    (KeywordInterval "INTERVAL")
    (NumberLiteral
      (Whitespace " ")
      (Number "7"))
    (Whitespace " ")
    (Identifier "DAY"))
  (RParen ")"))"#
  );
}

/// BigQuery MAP_AGG(key, val) map aggregation
#[test]
fn bigquery__map_agg__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "MAP_AGG(key_col, val_col)",
    r#"(CallExpression
  (Identifier "MAP_AGG")
  (LParen "(")
  (Identifier "key_col")
  (Comma ",")
  (Whitespace " ")
  (Identifier "val_col")
  (RParen ")"))"#
  );
}

/// BigQuery HLL_COUNT.INIT(col) HyperLogLog sketch
#[test]
fn bigquery__hll_count_init__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "HLL_COUNT.INIT(col)",
    r#"(CallExpression
  (DotExpression
    (Identifier "HLL_COUNT")
    (Dot ".")
    (Identifier "INIT"))
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery GENERATE_RANGE_ARRAY range function (parses as CallExpression with IntervalLiteral)
#[test]
fn bigquery__generate_range_array__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "GENERATE_RANGE_ARRAY(r, INTERVAL 1 DAY)",
    r#"(CallExpression
  (Identifier "GENERATE_RANGE_ARRAY")
  (LParen "(")
  (Identifier "r")
  (Comma ",")
  (IntervalLiteral
    (Whitespace " ")
    (KeywordInterval "INTERVAL")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (Identifier "DAY"))
  (RParen ")"))"#
  );
}

/// BigQuery AEAD.DECRYPT_BYTES encryption function (DotExpression + CallExpression)
#[test]
fn bigquery__aead_decrypt__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "AEAD.DECRYPT_BYTES(keyset, ciphertext, aad)",
    r#"(CallExpression
  (DotExpression
    (Identifier "AEAD")
    (Dot ".")
    (Identifier "DECRYPT_BYTES"))
  (LParen "(")
  (Identifier "keyset")
  (Comma ",")
  (Whitespace " ")
  (Identifier "ciphertext")
  (Comma ",")
  (Whitespace " ")
  (Identifier "aad")
  (RParen ")"))"#
  );
}

/// BigQuery ZSTD_COMPRESS compression function
#[test]
fn bigquery__zstd_compress__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ZSTD_COMPRESS(value)",
    r#"(CallExpression
  (Identifier "ZSTD_COMPRESS")
  (LParen "(")
  (KeywordValue "value")
  (RParen ")"))"#
  );
}

/// BigQuery ELEMENT_ID graph element function
#[test]
fn bigquery__element_id__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ELEMENT_ID(node)",
    r#"(CallExpression
  (Identifier "ELEMENT_ID")
  (LParen "(")
  (Identifier "node")
  (RParen ")"))"#
  );
}

/// BigQuery FORMAT('%d %s', 1, 'x'): format function with format string and mixed args
#[test]
fn bigquery__expr__format_function__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT FORMAT('%d %s', 1, 'x') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "FORMAT")
        (LParen "(")
        (StringLiteral
          (String "'%d %s'"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'x'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery SAFE.SUBSTR(col, 1, 5): SAFE. prefix for null-on-error string function
#[test]
fn bigquery__expr__safe_substr__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT SAFE.SUBSTR(col, 1, 5) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "SAFE")
          (Dot ".")
          (Identifier "SUBSTR"))
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "5"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery NET.IP_FROM_STRING('1.2.3.4'): NET. prefix network function
#[test]
fn bigquery__expr__net_ip_from_string__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT NET.IP_FROM_STRING('1.2.3.4') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "NET")
          (Dot ".")
          (Identifier "IP_FROM_STRING"))
        (LParen "(")
        (StringLiteral
          (String "'1.2.3.4'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery JSON_VALUE(col, '$.key'): JSON value extraction by path
#[test]
fn bigquery__expr__json_value__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT JSON_VALUE(col, '$.key') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "JSON_VALUE")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'$.key'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery JSON_QUERY(col, '$.key'): JSON query by path
#[test]
fn bigquery__expr__json_query__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT JSON_QUERY(col, '$.key') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "JSON_QUERY")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'$.key'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery SAFE.function(...) prefix for NULL-on-error function calls (DotExpression + CallExpression)
#[test]
fn bigquery__expr__safe_prefix__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE.TO_INT64('abc')",
    r#"(CallExpression
  (DotExpression
    (Identifier "SAFE")
    (Dot ".")
    (Identifier "TO_INT64"))
  (LParen "(")
  (StringLiteral
    (String "'abc'"))
  (RParen ")"))"#
  );
}

/// BigQuery NET.HOST() and similar dot-prefixed functions (DotExpression + CallExpression)
#[test]
fn bigquery__expr__net_functions__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "NET.HOST('http://example.com')",
    r#"(CallExpression
  (DotExpression
    (Identifier "NET")
    (Dot ".")
    (Identifier "HOST"))
  (LParen "(")
  (StringLiteral
    (String "'http://example.com'"))
  (RParen ")"))"#
  );
}

/// BigQuery HLL_COUNT.INIT() sketch functions (DotExpression + CallExpression)
#[test]
fn bigquery__expr__hll_count_functions__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "HLL_COUNT.INIT(col, 15)",
    r#"(CallExpression
  (DotExpression
    (Identifier "HLL_COUNT")
    (Dot ".")
    (Identifier "INIT"))
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "15"))
  (RParen ")"))"#
  );
}
