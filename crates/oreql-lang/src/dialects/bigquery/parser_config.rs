use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{ColumnGeneratedConstraintConfig, DialectParser, DialectParserConfig};
use crate::dialects::BigqueryDialect;
use crate::types::SyntaxDispatchEntry;
use crate::types::{InfixOperator, PrefixOperator};

pub static BIGQUERY_PARSER_CONFIG: LazyLock<DialectParserConfig<BigqueryDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<BigqueryDialect>::default();
    DialectParserConfig::builder()
      // BigQuery `ANY TYPE` wildcard type for templated UDFs
      .with_data_type_handler(Some(
        super::handlers::parse_bigquery_data_type,
      ))
      // BigQuery reserves SAFE_CAST and TRY_CAST as function keywords: not bare identifiers
      // BigQuery TABLE keyword can appear as an identifier argument (e.g. VECTOR_SEARCH(TABLE t, ...))
      .with_allowed_unquoted_identifier_tokens(
        (base.allowed_unquoted_identifier_tokens - KeywordSafeCast - KeywordTryCast) | KeywordTable
          | KeywordData
          | KeywordError
          | KeywordType,
      )
      // BigQuery STRUCT<field_name TYPE, ...> uses space-separated field definitions
      .with_allow_space_separated_struct_fields(true)
      // BigQuery OBJECT(name TYPE, ...) typed object: register as data type, parse fields with column-definition logic
      .with_data_type_keywords(base.data_type_keywords | KeywordObject | KeywordGraphElement | KeywordGraphPath)
      .with_data_type_parameters_handler(Some(
        super::handlers::parse_bigquery_data_type_parameters,
      ))
      // BigQuery RANGE<DATE|DATETIME|TIMESTAMP> range type (2023+)
      .with_nested_type_keywords(base.nested_type_keywords | KeywordRange | KeywordGraphElement | KeywordGraphPath)
      // BigQuery ALTER VIEW / MATERIALIZED VIEW SET OPTIONS (...)
      .with_alter_object_actions(base.alter_object_actions.extend(&[(
        &[KeywordSet, KeywordOptions],
        SyntaxDispatchEntry::handler(5, |context| {
          context.eat_next_significant_token::<BigqueryDialect>(); // SET
          context.eat_next_significant_token::<BigqueryDialect>(); // OPTIONS
          BigqueryDialect::parse_atom(context); // (key=val, ...)
        }),
      )]))
      // BigQuery RESPECT NULLS / IGNORE NULLS postfix in window and aggregate functions
      .with_infix_operators(base.infix_operators.extend(&[
        (
          &[KeywordIgnore, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<BigqueryDialect>(config)
          }),
        ),
        (
          &[KeywordRespect, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<BigqueryDialect>(config)
          }),
        ),
      ]))
      // BigQuery `@@name.field` system variable expression (e.g. @@error.message, @@row_count)
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          &[DAt],
          PrefixOperator::handler(0, |context, _config| {
            context.builder.start_node();
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // @@
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::Operator);
            BigqueryDialect::parse_name_reference(context); // error.message / row_count / etc
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::UnaryExpression);
          }),
        ),
        // BigQuery TABLE and MODEL as expression prefix atoms (e.g. VECTOR_SEARCH(TABLE t, ...), ML.PREDICT(MODEL m, ...))
        (
          &[KeywordTable],
          PrefixOperator::handler(0, |context, _config| {
            context.builder.start_node();
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // TABLE
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::Operator);
            BigqueryDialect::parse_name_reference(context); // table_name
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::UnaryExpression);
          }),
        ),
        (
          &[KeywordModel],
          PrefixOperator::handler(0, |context, _config| {
            context.builder.start_node();
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // MODEL
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::Operator);
            BigqueryDialect::parse_name_reference(context); // model_name
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::UnaryExpression);
          }),
        ),
        // BigQuery `WITH(var AS expr, ..., result_expr)` inline local variable binding
        (
          &[KeywordWith, LParen],
          PrefixOperator::handler(0, super::handlers::parse_bigquery_with_expression),
        ),
        // BigQuery `RANGE<DATE|DATETIME|TIMESTAMP> 'value'` range literal
        (
          &[KeywordRange, Lt],
          PrefixOperator::handler(0, super::handlers::parse_bigquery_range_literal),
        ),
      ]))
      // BigQuery `col TYPE AS expr` AI-generated / computed column without parentheses
      .with_column_constraints(base.column_constraints.extend(&[(
        &[KeywordAs],
        SyntaxDispatchEntry::handler(2, |context| {
          context.parse_column_as_generated_constraint::<BigqueryDialect>(
            &ColumnGeneratedConstraintConfig {
              storage_keywords: &[],
            },
          )
        }),
      )]))
      // BigQuery WITH CONNECTION: must precede general WITH handling so it is not treated as a CTE
      .with_create_table_post_name_properties(
        base.create_table_post_name_properties.extend(&[(
          &[KeywordWith, KeywordConnection],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // WITH
            context.eat_next_significant_token::<BigqueryDialect>(); // CONNECTION
            BigqueryDialect::parse_name_reference(context); // connection_name
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::WithProperty);
          }),
        )]),
      )
      // BigQuery UNNEST WITH OFFSET: `FROM UNNEST(arr) AS x WITH OFFSET AS pos`
      .with_table_expression_postfixes(
        base.table_expression_postfixes.extend(&[(
          &[KeywordWith, KeywordOffset],
          SyntaxDispatchEntry::handler(5, |context| {
            context.eat_next_significant_token::<BigqueryDialect>(); // WITH
            context.eat_next_significant_token::<BigqueryDialect>(); // OFFSET
            // Optional alias: AS pos
            let has_as = context.eat_if::<BigqueryDialect>(KeywordAs);
            if has_as
              || matches!(
                context.next_significant_kind::<BigqueryDialect>(),
                Identifier
              )
            {
              BigqueryDialect::parse_identifier(context);
            }
            context
              .builder
              .finish_node(crate::OreqlSyntaxKind::WithOffsetClause);
          }),
        )]),
      )
      // BigQuery SELECT AS STRUCT / SELECT AS VALUE modifiers
      .with_select_clause_modifiers(base.select_clause_modifiers.extend(&[
        (
          // `SELECT AS STRUCT col1, col2`: output rows as STRUCT values
          &[KeywordAs, KeywordStruct],
          SyntaxDispatchEntry::keyword(5),
        ),
        (
          // `SELECT AS VALUE col`: output each row as a scalar value
          &[KeywordAs, KeywordValue],
          SyntaxDispatchEntry::keyword(5),
        ),
        (
          // `SELECT WITH DIFFERENTIAL_PRIVACY OPTIONS (epsilon=..., delta=...) agg FROM t`
          &[KeywordWith, KeywordDifferentialPrivacy],
          SyntaxDispatchEntry::handler(
            5,
            super::handlers::parse_bigquery_differential_privacy,
          ),
        ),
      ]))
      // BigQuery aggregate functions: HAVING MAX|MIN and LIMIT inside function call arguments
      .with_function_call_post_args(base.function_call_post_args.extend(&[
        (
          // HAVING {MAX|MIN} expr: filter aggregate to row with max/min value
          &[KeywordHaving],
          SyntaxDispatchEntry::handler(15, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // HAVING
            // MAX or MIN keyword
            context.eat_next_significant_token::<BigqueryDialect>();
            BigqueryDialect::parse_expression(context);
            context.builder.finish_node(HavingClause);
          }),
        ),
        (
          // LIMIT n: limit number of output rows from ARRAY_AGG etc
          &[KeywordLimit],
          SyntaxDispatchEntry::handler(20, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // LIMIT
            BigqueryDialect::parse_expression(context);
            context.builder.finish_node(LimitClause);
          }),
        ),
      ]))
      // BigQuery compound statement: BEGIN...END (not a transaction begin)
      .with_statements(base.statements.extend(&[
        (
          // EXPORT DATA OPTIONS (...) AS SELECT
          &[KeywordExport],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // EXPORT
            // DATA
            if context.is_at_significant_kind::<BigqueryDialect>(KeywordData) {
              context.eat_next_significant_token::<BigqueryDialect>(); // DATA
            }
            // OPTIONS (...)
            if context.is_at_significant_kind::<BigqueryDialect>(KeywordOptions) {
              context.builder.start_node();
              context.eat_next_significant_token::<BigqueryDialect>(); // OPTIONS
              if context.is_at_significant_kind::<BigqueryDialect>(LParen) {
                BigqueryDialect::parse_atom(context); // (...)
              }
              context.builder.finish_node(OptionsProperty);
            }
            if context.eat_if::<BigqueryDialect>(KeywordAs) {
              BigqueryDialect::parse_dml_query_statement(context);
            }
            context.builder.finish_node(ExportStatement);
          }),
        ),
        (
          // LOAD DATA [INFILE] 'path' [OVERWRITE] INTO TABLE t
          &[KeywordLoad],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // LOAD
            // DATA
            if context.is_at_significant_kind::<BigqueryDialect>(KeywordData) {
              context.eat_next_significant_token::<BigqueryDialect>(); // DATA
            }
            context.eat_if::<BigqueryDialect>(KeywordInfile);
            BigqueryDialect::parse_expression(context); // path
            if context.eat_if::<BigqueryDialect>(KeywordInto) {
              context.eat_if::<BigqueryDialect>(KeywordTable);
              BigqueryDialect::parse_name_reference(context);
            }
            context.builder.finish_node(LoadStatement);
          }),
        ),
        (
          // Override base BEGIN (transaction) with compound statement at higher priority
          // BigQuery extends BEGIN...END with an optional EXCEPTION WHEN ERROR THEN block
          &[KeywordBegin],
          SyntaxDispatchEntry::handler(5, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // BEGIN
            context.parse_psm_body_until::<BigqueryDialect>(&[KeywordEnd, KeywordException]);
            // Optional EXCEPTION WHEN ERROR THEN handler block
            if context.is_at_significant_kind::<BigqueryDialect>(KeywordException) {
              context.builder.start_node();
              context.eat_next_significant_token::<BigqueryDialect>(); // EXCEPTION
              context.eat_if::<BigqueryDialect>(KeywordWhen);
              // ERROR
              context.eat_if::<BigqueryDialect>(KeywordError);
              context.eat_if::<BigqueryDialect>(KeywordThen);
              context.parse_psm_body_until::<BigqueryDialect>(&[KeywordEnd]);
              context.builder.finish_node(ExceptionClause);
            }
            context.eat_if::<BigqueryDialect>(KeywordEnd);
            context.builder.finish_node(CompoundStatement);
          }),
        ),
        (
          // EXECUTE IMMEDIATE expr [INTO vars] [USING exprs]
          &[KeywordExecute, KeywordImmediate],
          SyntaxDispatchEntry::handler(2, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // EXECUTE
            context.eat_if::<BigqueryDialect>(KeywordImmediate);
            BigqueryDialect::parse_expression(context);
            if context.eat_if::<BigqueryDialect>(KeywordInto) {
              context.parse_comma_separated_expressions::<BigqueryDialect>();
            }
            if context.eat_if::<BigqueryDialect>(KeywordUsing) {
              context.parse_comma_separated_expressions::<BigqueryDialect>();
            }
            context.builder.finish_node(ExecuteImmediateStatement);
          }),
        ),
        (
          // RAISE [USING MESSAGE = expr]
          &[KeywordRaise],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // RAISE
            if context.eat_if::<BigqueryDialect>(KeywordUsing) {
              // MESSAGE = expr
              BigqueryDialect::parse_expression(context);
            }
            context.builder.finish_node(RaiseStatement);
          }),
        ),
        (
          // FOR row IN (SELECT...) DO stmts; END FOR - BigQuery for-loop form
          &[KeywordFor],
          SyntaxDispatchEntry::handler(5, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<BigqueryDialect>(); // FOR
            // Loop variable
            if context
              .next_significant_kind::<BigqueryDialect>()
              .is_can_be_identifier_group()
            {
              BigqueryDialect::parse_identifier(context);
            }
            // IN (SELECT...)
            if context.eat_if::<BigqueryDialect>(KeywordIn) {
              context.builder.start_node();
              context.expect::<BigqueryDialect>(
                LParen,
                crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
              );
              BigqueryDialect::parse_dml_query_statement(context);
              context.expect::<BigqueryDialect>(
                RParen,
                crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
              );
              context.builder.finish_node(SubqueryExpression);
            }
            context.eat_if::<BigqueryDialect>(KeywordDo);
            context.parse_psm_body_until::<BigqueryDialect>(&[KeywordEnd]);
            context.eat_if::<BigqueryDialect>(KeywordEnd);
            context.eat_if::<BigqueryDialect>(KeywordFor);
            context.builder.finish_node(ForStatement);
          }),
        ),
      ]))
      .build()
  });
