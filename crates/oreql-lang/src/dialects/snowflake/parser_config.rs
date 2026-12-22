use std::sync::LazyLock;

use crate::base_dialect::DialectParserConfig;
use crate::base_dialect::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig, DialectParser,
};
use crate::dialects::SnowflakeDialect;
use crate::dialects::snowflake::handlers::parse_snowflake_grant_grantee_suffix;
use crate::types::{InfixOperator, PrefixOperator, SyntaxDispatchEntry};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind::*};

pub static SNOWFLAKE_PARSER_CONFIG: LazyLock<DialectParserConfig<SnowflakeDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<SnowflakeDialect>::default();
    DialectParserConfig::builder()
      .with_grant_grantee_suffix_handler(Some(
        parse_snowflake_grant_grantee_suffix,
      ))
      // Snowflake: col ILIKE 'pattern', qualified positional t.$1, colon access, and other infix operators
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          &[LBrace],
          PrefixOperator::handler(
            0,
            super::handlers::parse_snowflake_object_construct,
          ),
        ),
        (
          &[KeywordPrior],
          PrefixOperator::handler(
            0,
            super::handlers::parse_snowflake_prior_prefix,
          ),
        ),
        (
          &[KeywordConnectByRoot],
          PrefixOperator::handler(
            90,
            super::handlers::parse_snowflake_connect_by_root_prefix,
          ),
        ),
      ]))
      .with_infix_operators(base.infix_operators.extend(&[
        (
          &[Dot],
          InfixOperator::handler(
            200,
            super::handlers::parse_snowflake_dot_expression,
          ),
        ),
        (&[DStar], InfixOperator::left(95)),
        (
          &[Colon],
          InfixOperator::handler(
            200,
            super::handlers::parse_snowflake_colon_access,
          ),
        ),
        (
          &[DArrow],
          InfixOperator::handler(
            10,
            super::handlers::parse_snowflake_json_access_text,
          ),
        ),
        (
          &[KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<SnowflakeDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<SnowflakeDialect>(config)
          }),
        ),
      ]))
      // Wire `@stage` as a table expression prefix for FROM clause stage references
      .with_table_expression_prefixes(
        base.table_expression_prefixes.extend(&[(
          &[At],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_stage_reference,
          ),
        )]),
      )
      // Wire `SAMPLE (...)`, `AT (...)`, `BEFORE (...)` as table expression postfixes
      .with_table_expression_postfixes(
        base.table_expression_postfixes.extend(&[
          (
            &[KeywordSample],
            SyntaxDispatchEntry::handler(
              10,
              super::handlers::parse_snowflake_sample_clause,
            ),
          ),
          (
            &[KeywordAt, LParen],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_snowflake_at_time_travel,
            ),
          ),
          (
            &[KeywordBefore, LParen],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_snowflake_before_time_travel,
            ),
          ),
          (
            &[KeywordChanges, LParen],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_snowflake_changes_clause,
            ),
          ),
          (
            &[KeywordEnd, LParen],
            SyntaxDispatchEntry::handler(
              20,
              super::handlers::parse_snowflake_end_time_travel,
            ),
          ),
        ]),
      )
      // Snowflake does not allow schema + CTAS in one statement (no CREATE TABLE t (cols) AS SELECT ...)
      .with_ctas_support(crate::base_dialect::parser_config::CtasSupport::ALLOWED_AS_SCHEMA)
      // Snowflake: USE WAREHOUSE wh / USE ROLE r (DATABASE and SCHEMA handled by base)
      .with_use_prefix_modifiers(base.use_prefix_modifiers.extend(&[
        (
          &[KeywordWarehouse],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordRole],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      // Snowflake: ALTER WAREHOUSE wh SUSPEND/RESUME/RENAME TO/SET
      .with_alter_objects(base.alter_objects.extend(&[(
        &[KeywordWarehouse],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_snowflake_alter_warehouse,
        ),
      )]))
      // SAMPLE and CONNECT BY must not be consumed as bare table aliases
      .with_table_alias_tokens(base.table_alias_tokens - KeywordSample - KeywordConnectBy)
      // Snowflake: MERGE ... WHEN MATCHED THEN UPDATE ALL BY NAME
      //            MERGE ... WHEN NOT MATCHED THEN INSERT ALL BY NAME
      .with_merge_when_actions(base.merge_when_actions.extend(&[
        (
          &[KeywordUpdate, KeywordAll],
          SyntaxDispatchEntry::handler(15, |context| {
            context.parse_snowflake_merge_update_all_by_name()
          }),
        ),
        (
          &[KeywordInsert, KeywordAll],
          SyntaxDispatchEntry::handler(15, |context| {
            context.parse_snowflake_merge_insert_all_by_name()
          }),
        ),
      ]))
      // Snowflake: INSERT OVERWRITE INTO t AS a DELETING WHERE (cond) SELECT
      .with_insert_pre_body_clauses(base.insert_pre_body_clauses.extend(&[(
        &[KeywordDeleting, KeywordWhere],
        SyntaxDispatchEntry::unique_handler(5, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<SnowflakeDialect>(); // DELETING
          SnowflakeDialect::parse_where_clause(context);
          context
            .builder
            .finish_node(crate::OreqlSyntaxKind::DeletingWhereClause);
        }),
      )]))
      .extend_create_table_post_body_properties(&[
        (
          &[KeywordClusterBy],
          SyntaxDispatchEntry::handler(1, |context| {
            use crate::OreqlSyntaxKind::ClusterByProperty;
            use crate::base_dialect::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
            context.parse_table_property::<SnowflakeDialect>(&TablePropertyConfig {
              node_kind: ClusterByProperty,
              prefix: &[KeywordClusterBy],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::ExpressionList,
            })
          }),
        ),
        (
          &[KeywordComment],
          SyntaxDispatchEntry::handler(1, |context| {
            use crate::OreqlSyntaxKind::CommentProperty;
            use crate::base_dialect::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
            context.parse_table_property::<SnowflakeDialect>(&TablePropertyConfig {
              node_kind: CommentProperty,
              prefix: &[KeywordComment],
              eq: PropertyEqMode::Optional,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          &[KeywordDataRetentionTimeInDays],
          SyntaxDispatchEntry::handler(1, |context| {
            use crate::OreqlSyntaxKind::DataRetentionTimeProperty;
            use crate::base_dialect::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
            context.parse_table_property::<SnowflakeDialect>(&TablePropertyConfig {
              node_kind: DataRetentionTimeProperty,
              prefix: &[KeywordDataRetentionTimeInDays],
              eq: PropertyEqMode::Optional,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
      ])
      // Snowflake: CREATE [SECURE] [RECURSIVE] VIEW
      .with_create_view_prefix_modifiers(
        base.create_view_prefix_modifiers.extend(&[
          (
            &[KeywordSecure],
            SyntaxDispatchEntry::keyword(3),
          ),
          (
            &[KeywordRecursive],
            SyntaxDispatchEntry::keyword(4),
          ),
        ]),
      )
      // Snowflake: CREATE VIEW v COPY GRANTS AS SELECT
      .with_create_view_post_name_properties(
        base.create_view_post_name_properties.extend(&[(
          &[KeywordCopy, KeywordGrants],
          SyntaxDispatchEntry::keyword(5),
        )]),
      )
      // Snowflake: ALTER TABLE ... SWAP WITH other_table
      //            ALTER TABLE ... CLUSTER BY (expr)
      //            ALTER TABLE ... SUSPEND/RESUME RECLUSTER
      //            ALTER TABLE ... DROP CLUSTERING KEY
      //            ALTER TABLE ... UNSET option
      //            ALTER TABLE ... ADD/DROP ROW ACCESS POLICY
      //            ALTER TABLE ... SET/UNSET TAG name = val
      //            ALTER TABLE ... ADD/DROP SEARCH OPTIMIZATION
      .with_alter_table_actions(base.alter_table_actions.extend(&[
        (
          &[KeywordModify, KeywordConstraint],
          SyntaxDispatchEntry::handler(
            11,
            super::handlers::parse_snowflake_alter_table_modify_constraint,
          ),
        ),
        (
          &[KeywordSwap, KeywordWith],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_swap_with,
          ),
        ),
        (
          &[KeywordClusterBy],
          SyntaxDispatchEntry::handler(10, |context| {
            use crate::base_dialect::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
            context.parse_table_property::<SnowflakeDialect>(&TablePropertyConfig {
              node_kind: ClusterByProperty,
              prefix: &[KeywordClusterBy],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::ExpressionList,
            })
          }),
        ),
        (
          &[KeywordSuspend, Identifier],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_recluster,
          ),
        ),
        (
          &[KeywordResume, Identifier],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_recluster,
          ),
        ),
        (
          &[KeywordDrop, Identifier, KeywordKey],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_recluster,
          ),
        ),
        (
          &[KeywordUnset],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_unset,
          ),
        ),
        (
          &[KeywordAdd, KeywordRow, KeywordAccess, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            4,
            super::handlers::parse_snowflake_alter_table_add_row_access_policy,
          ),
        ),
        (
          &[KeywordDrop, KeywordRow, KeywordAccess, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            4,
            super::handlers::parse_snowflake_alter_table_drop_row_access_policy,
          ),
        ),
        (
          &[KeywordSet, KeywordTag],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_tag_action,
          ),
        ),
        (
          &[KeywordUnset, KeywordTag],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_tag_action,
          ),
        ),
        (
          &[KeywordAdd, KeywordSearch],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_search_optimization,
          ),
        ),
        (
          &[KeywordDrop, KeywordSearch],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_table_search_optimization,
          ),
        ),
      ]))
      // Snowflake: ALTER TABLE ... SET DATA_RETENTION_TIME_IN_DAYS = n
      //            ALTER TABLE ... SET COMMENT = 'text'
      //            ALTER TABLE ... SET CHANGE_TRACKING = TRUE (and other identifier-keyed options)
      .with_alter_table_set_options(base.alter_table_set_options.extend(&[
        (
          &[KeywordDataRetentionTimeInDays],
          SyntaxDispatchEntry::handler(10, |context| {
            use crate::base_dialect::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
            context.parse_table_property::<SnowflakeDialect>(&TablePropertyConfig {
              node_kind: DataRetentionTimeProperty,
              prefix: &[KeywordDataRetentionTimeInDays],
              eq: PropertyEqMode::Optional,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          &[KeywordComment],
          SyntaxDispatchEntry::handler(10, |context| {
            use crate::base_dialect::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
            context.parse_table_property::<SnowflakeDialect>(&TablePropertyConfig {
              node_kind: CommentProperty,
              prefix: &[KeywordComment],
              eq: PropertyEqMode::Optional,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          // Catchall for identifier-keyed SET options (CHANGE_TRACKING, ENABLE_SCHEMA_EVOLUTION, etc.)
          &[Identifier],
          SyntaxDispatchEntry::handler(
            5,
            super::handlers::parse_snowflake_alter_table_set_key_value,
          ),
        ),
      ]))
      // Snowflake: ALTER TABLE ... MODIFY COLUMN col COMMENT 'text'
      //            ALTER TABLE ... MODIFY COLUMN col SET MASKING POLICY name
      //            ALTER TABLE ... MODIFY COLUMN col UNSET MASKING POLICY
      .extend_alter_column_actions(&[
        (
          &[KeywordComment],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_column_comment,
          ),
        ),
        (
          &[KeywordSet, KeywordMasking, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_column_set_masking_policy,
          ),
        ),
        (
          &[KeywordUnset, KeywordMasking, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_snowflake_alter_column_unset_masking_policy,
          ),
        ),
      ])
      .with_select_star_modifiers(base.select_star_modifiers.extend(&[(
        &[KeywordRename],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_select_rename_modifier::<SnowflakeDialect>()
        }),
      )]))
      .extend_create_table_post_body_properties(&[
        (
          &[KeywordWith, KeywordRow, KeywordAccess, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            4,
            super::handlers::parse_snowflake_row_access_policy,
          ),
        ),
        (
          &[KeywordJoin, KeywordPolicy],
          SyntaxDispatchEntry::handler(2, |context| {
            super::handlers::parse_snowflake_policy_property(context, JoinPolicyProperty)
          }),
        ),
        (
          &[Identifier, KeywordPolicy],
          SyntaxDispatchEntry::handler(2, |context| {
            super::handlers::parse_snowflake_policy_property(context, AggregationPolicyProperty)
          }),
        ),
        (
          &[KeywordCopy, KeywordGrants],
          SyntaxDispatchEntry::handler(2, |context| {
            context.parse_create_table_copy::<SnowflakeDialect>()
          }),
        ),
        (
          &[KeywordCopy, Identifier],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_copy_tags,
          ),
        ),
        (
          &[KeywordWith, Identifier],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_with_contact_property,
          ),
        ),
        (
          &[Identifier, Identifier, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            3,
            super::handlers::parse_snowflake_storage_lifecycle_policy_property,
          ),
        ),
        (
          &[Identifier],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_alter_table_set_key_value,
          ),
        ),
      ])
      .extend_column_constraints(&[
        (
          &[Identifier, KeywordPolicy],
          SyntaxDispatchEntry::handler(2, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<SnowflakeDialect>(); // AGGREGATION
            context.eat_next_significant_token::<SnowflakeDialect>(); // POLICY
            SnowflakeDialect::parse_identifier(context); // policy name
            // Optional ENTITY KEY (col)
            if matches!(
              context.next_significant_kind::<SnowflakeDialect>(),
              Identifier
            ) {
              let peek = context.peek_next_significant_token::<SnowflakeDialect>();
              let start = peek.string.start_byte_offset as usize;
              let end = peek.string.end_byte_offset as usize;
              if context
                .source_bytes()
                .get(start..end)
                .map(|s| s.eq_ignore_ascii_case(b"ENTITY"))
                .unwrap_or(false)
              {
                context.eat_next_significant_token::<SnowflakeDialect>(); // ENTITY
                context.eat_if::<SnowflakeDialect>(KeywordKey);
                if context.is_at_significant_kind::<SnowflakeDialect>(LParen) {
                  context.expect::<SnowflakeDialect>(
                    LParen,
                    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
                  );
                  SnowflakeDialect::parse_identifier(context);
                  while context.eat_if::<SnowflakeDialect>(Comma) {
                    SnowflakeDialect::parse_identifier(context);
                  }
                  context.expect::<SnowflakeDialect>(
                    RParen,
                    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
                  );
                }
              }
            }
            context.builder.finish_node(AggregationPolicyConstraint);
          }),
        ),
        (
          &[KeywordJoin, KeywordPolicy],
          SyntaxDispatchEntry::handler(2, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<SnowflakeDialect>(); // JOIN
            context.eat_next_significant_token::<SnowflakeDialect>(); // POLICY
            SnowflakeDialect::parse_identifier(context); // policy name
            // Optional ALLOWED JOIN KEYS (col)
            if matches!(
              context.next_significant_kind::<SnowflakeDialect>(),
              Identifier
            ) {
              let peek = context.peek_next_significant_token::<SnowflakeDialect>();
              let start = peek.string.start_byte_offset as usize;
              let end = peek.string.end_byte_offset as usize;
              if context
                .source_bytes()
                .get(start..end)
                .map(|s| s.eq_ignore_ascii_case(b"ALLOWED"))
                .unwrap_or(false)
              {
                context.eat_next_significant_token::<SnowflakeDialect>(); // ALLOWED
                context.eat_if::<SnowflakeDialect>(KeywordJoin);
                if matches!(
                  context.next_significant_kind::<SnowflakeDialect>(),
                  Identifier
                ) {
                  context.eat_next_significant_token::<SnowflakeDialect>(); // KEYS
                }
                if context.is_at_significant_kind::<SnowflakeDialect>(LParen) {
                  context.expect::<SnowflakeDialect>(
                    LParen,
                    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
                  );
                  SnowflakeDialect::parse_identifier(context);
                  while context.eat_if::<SnowflakeDialect>(Comma) {
                    SnowflakeDialect::parse_identifier(context);
                  }
                  context.expect::<SnowflakeDialect>(
                    RParen,
                    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
                  );
                }
              }
            }
            context.builder.finish_node(JoinPolicyConstraint);
          }),
        ),
        (
          &[KeywordMasking, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_masking_policy_constraint,
          ),
        ),
        (
          &[KeywordProjection, KeywordPolicy],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_projection_policy_constraint,
          ),
        ),
        (
          &[KeywordTag],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_tag_constraint,
          ),
        ),
        (
          &[KeywordCollate],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_simple_column_constraint::<SnowflakeDialect>(&ColumnConstraintConfig {
              node_kind: CollateConstraint,
              prefix: &[KeywordCollate],
              value: ColumnConstraintValue::Expression,
              constraint_modifiers: None,
            })
          }),
        ),
        (
          // Snowflake IDENTITY START n INCREMENT n [ORDER|NOORDER]: keyword form without parens
          // Longer prefix wins over base `[KeywordIdentity]` (rank 2 > 1)
          &[KeywordIdentity, KeywordStart],
          SyntaxDispatchEntry::handler(2, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<SnowflakeDialect>(); // IDENTITY
            context.eat_next_significant_token::<SnowflakeDialect>(); // START
            context.eat_next_significant_token::<SnowflakeDialect>(); // n
            context.eat_if::<SnowflakeDialect>(KeywordIncrement);
            if context.is_at_significant_kind::<SnowflakeDialect>(Number) {
              context.eat_next_significant_token::<SnowflakeDialect>(); // n
            }
            // Optional ORDER / NOORDER (both are identifiers in Snowflake - ORDER BY is the keyword)
            if matches!(
              context.next_significant_kind::<SnowflakeDialect>(),
              Identifier
            ) {
              let peek = context.peek_next_significant_token::<SnowflakeDialect>();
              let start = peek.string.start_byte_offset as usize;
              let end = peek.string.end_byte_offset as usize;
              let text = &context.source_bytes()[start..end];
              if text.eq_ignore_ascii_case(b"ORDER") || text.eq_ignore_ascii_case(b"NOORDER") {
                context.eat_next_significant_token::<SnowflakeDialect>();
              }
            }
            context.builder.finish_node(GeneratedIdentityConstraint);
          }),
        ),
        (
          &[KeywordGenerated, KeywordAs],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_column_generated_constraint::<SnowflakeDialect>(
              &ColumnGeneratedConstraintConfig {
                storage_keywords: &[KeywordVirtual, KeywordMaterialized],
              },
            )
          }),
        ),
        (
          &[KeywordGenerated, KeywordAlways, KeywordAs],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_column_generated_constraint::<SnowflakeDialect>(
              &ColumnGeneratedConstraintConfig {
                storage_keywords: &[KeywordVirtual, KeywordMaterialized],
              },
            )
          }),
        ),
      ])
      // Snowflake: CREATE STREAM s ... and CREATE TASK t
      .extend_creatable_objects(&[
        (
          &[KeywordStream],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_create_stream,
          ),
        ),
        (
          &[KeywordAlert],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_create_alert,
          ),
        ),
        (
          &[KeywordTask],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_create_task,
          ),
        ),
        (
          &[KeywordStage],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_create_stage,
          ),
        ),
        (
          &[KeywordPipe],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_create_pipe,
          ),
        ),
        (
          &[KeywordFile, KeywordFormat],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_create_file_format,
          ),
        ),
      ])
      // Snowflake: CREATE TABLE t FROM BACKUP SET name ... (restore from backup)
      .extend_create_table_as_clauses(&[(
        &[KeywordFrom],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_snowflake_create_table_from,
        ),
      )])
      .extend_create_table_post_body_properties(&[(
        // Snowflake: CREATE TABLE t ... COPY = (COMMENTS, TAGS, GRANTS)
        &[KeywordCopy, Eq],
        SyntaxDispatchEntry::handler(
          3,
          super::handlers::parse_snowflake_copy_metadata,
        ),
      )])
      // Snowflake: CREATE [SECURE] [AGGREGATE] [OR ALTER] FUNCTION
      .with_create_routine_prefix_modifiers(
        base.create_routine_prefix_modifiers.extend(&[
          (
            &[KeywordSecure],
            SyntaxDispatchEntry::keyword(2),
          ),
          (
            &[KeywordAggregate],
            SyntaxDispatchEntry::keyword(3),
          ),
          (
            &[KeywordOr, KeywordAlter],
            SyntaxDispatchEntry::keyword(4),
          ),
        ]),
      )
      // Snowflake CREATE FUNCTION extra properties:
      //   VOLATILE at rank 15 (overrides base rank 25 so LANGUAGE(20) can follow)
      //   CALLED ON NULL INPUT
      //   RETURNS NULL ON NULL INPUT (longer match overrides RETURNS handler)
      //   Identifier (MEMOIZABLE) at rank 15
      //   COMMENT = expr
      //   COPY GRANTS
      //   Identifier = expr (RUNTIME_VERSION, HANDLER, PACKAGES, etc.): non-unique, repeatable after LANGUAGE
      //   Identifier AS Identifier (EXECUTE AS CALLER pattern): non-unique
      .with_create_function_properties(
        base.create_function_properties.extend(&[
          (
            &[KeywordVolatile],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordCalled],
            SyntaxDispatchEntry::handler(15, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // CALLED
              context.eat_if::<SnowflakeDialect>(KeywordOn);
              context.eat_if::<SnowflakeDialect>(KeywordNull);
              if matches!(
                context.next_significant_kind::<SnowflakeDialect>(),
                Identifier
              ) {
                context.eat_next_significant_token::<SnowflakeDialect>(); // INPUT
              }
            }),
          ),
          (
            &[KeywordReturns, KeywordNull],
            SyntaxDispatchEntry::handler(15, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // RETURNS
              context.eat_next_significant_token::<SnowflakeDialect>(); // NULL
              context.eat_if::<SnowflakeDialect>(KeywordOn);
              context.eat_if::<SnowflakeDialect>(KeywordNull);
              if matches!(
                context.next_significant_kind::<SnowflakeDialect>(),
                Identifier
              ) {
                context.eat_next_significant_token::<SnowflakeDialect>(); // INPUT
              }
            }),
          ),
          (
            &[Identifier],
            SyntaxDispatchEntry::keyword(15), // MEMOIZABLE (or other bare-identifier modifiers before LANGUAGE)
          ),
          (
            &[KeywordComment],
            SyntaxDispatchEntry::handler(15, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // COMMENT
              context.eat_if::<SnowflakeDialect>(Eq);
              SnowflakeDialect::parse_expression(context);
            }),
          ),
          (
            &[KeywordCopy, KeywordGrants],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[Identifier, Eq],
            SyntaxDispatchEntry::handler(25, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // Identifier (RUNTIME_VERSION etc.)
              context.eat_next_significant_token::<SnowflakeDialect>(); // =
              SnowflakeDialect::parse_expression(context);
            }),
          ),
        ]),
      )
      // Snowflake CREATE PROCEDURE extra properties (same pattern as FUNCTION):
      //   RETURNS type (not in base create_procedure_properties)
      //   VOLATILE rank override to 15
      //   CALLED ON NULL INPUT
      //   Identifier = expr (RUNTIME_VERSION, HANDLER, PACKAGES)
      //   Identifier AS Identifier (EXECUTE AS CALLER)
      .with_create_procedure_properties(
        base.create_procedure_properties.extend(&[
          (
            &[KeywordReturns],
            SyntaxDispatchEntry::handler(10, |context| {
              context.parse_routine_returns::<SnowflakeDialect>()
            }),
          ),
          (
            &[KeywordVolatile],
            SyntaxDispatchEntry::keyword(15),
          ),
          (
            &[KeywordCalled],
            SyntaxDispatchEntry::handler(15, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // CALLED
              context.eat_if::<SnowflakeDialect>(KeywordOn);
              context.eat_if::<SnowflakeDialect>(KeywordNull);
              if matches!(
                context.next_significant_kind::<SnowflakeDialect>(),
                Identifier
              ) {
                context.eat_next_significant_token::<SnowflakeDialect>(); // INPUT
              }
            }),
          ),
          (
            &[Identifier, Eq],
            SyntaxDispatchEntry::handler(25, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // Identifier
              context.eat_next_significant_token::<SnowflakeDialect>(); // =
              SnowflakeDialect::parse_expression(context);
            }),
          ),
          (
            &[KeywordExecute, KeywordAs],
            SyntaxDispatchEntry::handler(25, |context| {
              context.eat_next_significant_token::<SnowflakeDialect>(); // EXECUTE
              context.eat_next_significant_token::<SnowflakeDialect>(); // AS
              if matches!(
                context.next_significant_kind::<SnowflakeDialect>(),
                Identifier
              ) {
                context.eat_next_significant_token::<SnowflakeDialect>(); // CALLER / OWNER
              }
            }),
          ),
        ]),
      )
      // Snowflake DROP FUNCTION/PROCEDURE f(arg_type): consume parenthesized type list
      .extend_drop_post_name_properties(&[(
        &[LParen],
        SyntaxDispatchEntry::handler(10, |context| {
          context.eat_next_significant_token::<SnowflakeDialect>(); // (
          while !matches!(
            context.next_significant_kind::<SnowflakeDialect>(),
            RParen | Eof
          ) {
            context.eat_next_significant_token::<SnowflakeDialect>(); // type token
            context.eat_if::<SnowflakeDialect>(Comma);
          }
          context.eat_if::<SnowflakeDialect>(RParen);
        }),
      )])
      // Snowflake hierarchical queries: START WITH condition CONNECT BY [NOCYCLE] condition
      .extend_select_post_from_clauses(&[
        (
          &[KeywordStartWith],
          SyntaxDispatchEntry::unique_handler(
            15,
            super::handlers::parse_snowflake_start_with_clause,
          ),
        ),
        (
          &[KeywordConnectBy],
          SyntaxDispatchEntry::unique_handler(
            16,
            super::handlers::parse_snowflake_connect_by_clause,
          ),
        ),
      ])
      // Snowflake: EXECUTE IMMEDIATE 'sql_string' / LIST @stage / DEFINE STREAM|TASK
      .with_statements(base.statements.extend(&[
        (
          &[KeywordExecute, KeywordImmediate],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_execute_immediate,
          ),
        ),
        (
          &[KeywordList],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_snowflake_list_stage,
          ),
        ),
        (
          &[KeywordDefine, KeywordStream],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_define_stream,
          ),
        ),
        (
          &[KeywordDefine, KeywordTask],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_snowflake_define_task,
          ),
        ),
      ]))
      // Snowflake CREATE SEQUENCE extra properties:
      //   START [=] n: bare START keyword (without WITH) using equals syntax
      //   ORDER / NOORDER: both tokenize as Identifier in Snowflake
      .extend_create_sequence_properties(&[
        (
          &[KeywordStart],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<SnowflakeDialect>(); // START
            context.eat_if::<SnowflakeDialect>(Eq);
            SnowflakeDialect::parse_expression(context);
          }),
        ),
        (
          &[Identifier],
          SyntaxDispatchEntry::handler(1, |context| {
            // Handle ORDER and NOORDER as bare identifiers
            let peek = context.peek_next_significant_token::<SnowflakeDialect>();
            let start = peek.string.start_byte_offset as usize;
            let end = peek.string.end_byte_offset as usize;
            let text = &context.source_bytes()[start..end];
            if text.eq_ignore_ascii_case(b"ORDER") || text.eq_ignore_ascii_case(b"NOORDER") {
              context.eat_next_significant_token::<SnowflakeDialect>();
            }
          }),
        ),
      ])
      .with_from_tables_handler(Some(
        super::handlers::parse_snowflake_from_tables,
      ))
      .build()
  });
