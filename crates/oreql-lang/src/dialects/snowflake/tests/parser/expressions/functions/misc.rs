use super::*;

/// Snowflake UNIFORM(lo, hi, gen_expr) random data
#[test]
fn snowflake__uniform__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "UNIFORM(0, 100, RANDOM())",
    r#"(CallExpression
  (Identifier "UNIFORM")
  (LParen "(")
  (NumberLiteral
    (Number "0"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "RANDOM")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Snowflake RANDSTR(len, gen_expr) random string
#[test]
fn snowflake__randstr__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "RANDSTR(10, RANDOM())",
    r#"(CallExpression
  (Identifier "RANDSTR")
  (LParen "(")
  (NumberLiteral
    (Number "10"))
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "RANDOM")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Snowflake RESULT_SCAN('<query_id>') scan previous result
#[test]
fn snowflake__result_scan__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "RESULT_SCAN('abc123')",
    r#"(CallExpression
  (Identifier "RESULT_SCAN")
  (LParen "(")
  (StringLiteral
    (String "'abc123'"))
  (RParen ")"))"#
  );
}

/// Snowflake IS_ARRAY(expr) type predicate
#[test]
fn snowflake__is_array__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "IS_ARRAY(val)",
    r#"(CallExpression
  (Identifier "IS_ARRAY")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// Snowflake IS_OBJECT(expr) type predicate
#[test]
fn snowflake__is_object__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "IS_OBJECT(val)",
    r#"(CallExpression
  (Identifier "IS_OBJECT")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// Snowflake IS_VARCHAR(expr) type predicate
#[test]
fn snowflake__is_varchar__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "IS_VARCHAR(val)",
    r#"(CallExpression
  (Identifier "IS_VARCHAR")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// Snowflake IS_NULL_VALUE(expr) type predicate
#[test]
fn snowflake__is_null_value__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "IS_NULL_VALUE(val)",
    r#"(CallExpression
  (Identifier "IS_NULL_VALUE")
  (LParen "(")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// Snowflake AI_COMPLETE(prompt) Cortex AI function
#[test]
fn snowflake__ai_complete__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "AI_COMPLETE('mistral-7b', 'Hello')",
    r#"(CallExpression
  (Identifier "AI_COMPLETE")
  (LParen "(")
  (StringLiteral
    (String "'mistral-7b'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'Hello'"))
  (RParen ")"))"#
  );
}

/// Snowflake AI_EMBED(model, text) embedding function
#[test]
fn snowflake__ai_embed__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "AI_EMBED('e5-base-v2', col)",
    r#"(CallExpression
  (Identifier "AI_EMBED")
  (LParen "(")
  (StringLiteral
    (String "'e5-base-v2'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake AI_SIMILARITY(t1, t2) semantic similarity
#[test]
fn snowflake__ai_similarity__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "AI_SIMILARITY(col1, col2)",
    r#"(CallExpression
  (Identifier "AI_SIMILARITY")
  (LParen "(")
  (Identifier "col1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (RParen ")"))"#
  );
}

/// Snowflake AI_SUMMARIZE(text) AI summarization
#[test]
fn snowflake__ai_summarize__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "AI_SUMMARIZE(col)",
    r#"(CallExpression
  (Identifier "AI_SUMMARIZE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Snowflake AI_TRANSLATE(text, lang) AI translation
#[test]
fn snowflake__ai_translate__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "AI_TRANSLATE(col, 'en')",
    r#"(CallExpression
  (Identifier "AI_TRANSLATE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'en'"))
  (RParen ")"))"#
  );
}

/// Snowflake SEQ1(0) sequence generator
#[test]
fn snowflake__seq1__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "SEQ1(0)",
    r#"(CallExpression
  (Identifier "SEQ1")
  (LParen "(")
  (NumberLiteral
    (Number "0"))
  (RParen ")"))"#
  );
}

/// Snowflake SEQ2() sequence generator
#[test]
fn snowflake__seq2__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "SEQ2()",
    r#"(CallExpression
  (Identifier "SEQ2")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// Snowflake EQUAL_NULL(a, b): NULL-safe equality
#[test]
fn snowflake__equal_null__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "EQUAL_NULL(a, b)",
    r#"(CallExpression
  (Identifier "EQUAL_NULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// Snowflake GET_PATH(obj, 'key'): semi-structured path extraction
#[test]
fn snowflake__get_path__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "GET_PATH(obj, 'key')",
    r#"(CallExpression
  (Identifier "GET_PATH")
  (LParen "(")
  (Identifier "obj")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'key'"))
  (RParen ")"))"#
  );
}
