use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::OracleDialect;
use crate::types::{InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry};

pub static ORACLE_PARSER_CONFIG: LazyLock<DialectParserConfig<OracleDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<OracleDialect>::default();
    DialectParserConfig::builder()
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
        (
          &[KeywordStartWith],
          SyntaxDispatchEntry::unique_handler(15, |context| {
            super::handlers::parse_oracle_start_with_clause(context)
          }),
        ),
        (
          &[KeywordConnectBy],
          SyntaxDispatchEntry::unique_handler(16, |context| {
            super::handlers::parse_oracle_connect_by_clause(context)
          }),
        ),
        (
          &[KeywordModel],
          SyntaxDispatchEntry::unique_handler(20, |context| {
            super::handlers::parse_oracle_model_clause(context)
          }),
        ),
      ]))
      .with_create_view_prefix_modifiers(
        base.create_view_prefix_modifiers.extend(&[
          (
            &[KeywordOr, KeywordReplace],
            SyntaxDispatchEntry::keyword(10),
          ),
          (
            &[KeywordMaterialized],
            SyntaxDispatchEntry::keyword(20),
          ),
          (
            &[KeywordTemporary],
            SyntaxDispatchEntry::keyword(20),
          ),
        ]),
      )
      .with_create_routine_prefix_modifiers(
        base.create_routine_prefix_modifiers.extend(&[(
          &[KeywordOr, KeywordReplace],
          SyntaxDispatchEntry::keyword(10),
        )]),
      )
      .with_create_trigger_post_on_properties(
        base.create_trigger_post_on_properties.extend(&[(
          &[KeywordWhen],
          SyntaxDispatchEntry::handler(20, |context| {
            super::handlers::parse_oracle_trigger_when(context)
          }),
        )]),
      )
      .with_returning_post_clauses(base.returning_post_clauses.extend(&[(
        &[KeywordInto],
        SyntaxDispatchEntry::handler(10, |context| {
          super::handlers::parse_oracle_returning_into(context)
        }),
      )]))
      .with_create_trigger_prefix_modifiers(
        base.create_trigger_prefix_modifiers.extend(&[(
          &[KeywordOr, KeywordReplace],
          SyntaxDispatchEntry::keyword(10),
        )]),
      )
      .with_table_expression_prefixes(
        base.table_expression_prefixes.extend(&[(
          &[KeywordJsonTable],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_json_table::<OracleDialect>()
          }),
        )]),
      )
      .with_table_expression_postfixes(
        base.table_expression_postfixes.extend(&[
          (
            &[KeywordAs, KeywordOf],
            SyntaxDispatchEntry::handler(10, |context| {
              super::handlers::parse_oracle_as_of_postfix(context)
            }),
          ),
          (
            &[KeywordMatchRecognize],
            SyntaxDispatchEntry::handler(10, |context| {
              super::handlers::parse_oracle_match_recognize(context)
            }),
          ),
          (
            &[KeywordVersions, KeywordBetween],
            SyntaxDispatchEntry::handler(10, |context| {
              super::handlers::parse_oracle_versions_between(context)
            }),
          ),
        ]),
      )
      .with_statements(base.statements.extend(&[
        (
          &[KeywordFlashback],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_oracle_flashback(context)
          }),
        ),
        (
          &[KeywordExplain],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_oracle_explain(context)
          }),
        ),
        (
          &[KeywordAnalyze],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_oracle_analyze(context)
          }),
        ),
        (
          &[KeywordInsert],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_oracle_insert(context)
          }),
        ),
        (
          &[KeywordNull],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<OracleDialect>();
          }),
        ),
      ]))
      .with_creatable_objects(base.creatable_objects.extend(&[
        (
          &[KeywordProcedure],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_oracle_create_procedure(context)
          }),
        ),
        (
          &[KeywordDatabase, KeywordLink],
          SyntaxDispatchEntry::handler(2, |context| {
            super::handlers::parse_oracle_create_database_link(context)
          }),
        ),
        (
          &[KeywordSynonym],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_oracle_create_synonym(context)
          }),
        ),
      ]))
      .with_alter_table_actions(base.alter_table_actions.extend(&[
        (
          &[KeywordModify],
          SyntaxDispatchEntry::handler(10, |context| {
            super::handlers::parse_oracle_alter_table_modify(context)
          }),
        ),
        (
          &[KeywordEnable],
          SyntaxDispatchEntry::handler(10, |context| {
            super::handlers::parse_oracle_enable_disable_constraint(context)
          }),
        ),
        (
          &[KeywordDisable],
          SyntaxDispatchEntry::handler(10, |context| {
            super::handlers::parse_oracle_enable_disable_constraint(context)
          }),
        ),
        (
          &[KeywordRename, KeywordConstraint],
          SyntaxDispatchEntry::handler(20, |context| {
            super::handlers::parse_oracle_alter_table_rename_constraint(context)
          }),
        ),
        (
          &[KeywordAdd, LParen],
          SyntaxDispatchEntry::handler(20, |context| {
            super::handlers::parse_oracle_alter_table_add_parens(context)
          }),
        ),
        (
          &[KeywordDrop, LParen],
          SyntaxDispatchEntry::handler(20, |context| {
            super::handlers::parse_oracle_alter_table_drop_parens(context)
          }),
        ),
      ]))
      .with_drop_post_name_properties(base.drop_post_name_properties.extend(&[
        (
          &[KeywordConstraints],
          SyntaxDispatchEntry::keyword(20),
        ),
        (
          &[KeywordPurge],
          SyntaxDispatchEntry::keyword(30),
        ),
      ]))
      .with_create_sequence_properties(
        base.create_sequence_properties.extend(&[
          (
            &[KeywordNocache],
            SyntaxDispatchEntry::keyword(10),
          ),
          (
            &[KeywordNocycle],
            SyntaxDispatchEntry::keyword(10),
          ),
        ]),
      )
      .with_infix_operators(base.infix_operators.extend(&[
        (
          &[OuterJoinPlus],
          InfixOperator::handler(120, |context, _| {
            context.eat_next_significant_token::<OracleDialect>();
            context.builder.finish_node(UnaryExpression);
          }),
        ),
        (
          &[KeywordIs],
          InfixOperator::handler(50, |context, config| {
            super::handlers::parse_oracle_is_expression(context, config)
          }),
        ),
        (
          &[KeywordMultiset, KeywordUnion],
          InfixOperator::handler(50, |context, config| {
            super::handlers::parse_oracle_multiset_expression(context, config)
          }),
        ),
        (
          &[KeywordMultiset, KeywordIntersect],
          InfixOperator::handler(50, |context, config| {
            super::handlers::parse_oracle_multiset_expression(context, config)
          }),
        ),
        (
          &[KeywordMultiset, KeywordExcept],
          InfixOperator::handler(50, |context, config| {
            super::handlers::parse_oracle_multiset_expression(context, config)
          }),
        ),
      ]))
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          &[KeywordPrior],
          PrefixOperator::handler(90, |context, config| {
            super::handlers::parse_oracle_prefix_unary(context, config)
          }),
        ),
        (
          &[KeywordConnectByRoot],
          PrefixOperator::handler(90, |context, config| {
            super::handlers::parse_oracle_prefix_unary(context, config)
          }),
        ),
      ]))
      .with_truncate_post_name_properties(
        base.truncate_post_name_properties.extend(&[(
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(10, |context| {
            context.eat_next_significant_token::<OracleDialect>(); // DROP
            if context.next_significant_kind::<OracleDialect>() == Identifier {
              context.eat_next_significant_token::<OracleDialect>(); // STORAGE
            }
          }),
        )]),
      )
      .extend_cte_post_query_clauses(&[
        (
          &[KeywordSearch],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_cte_search_clause::<OracleDialect>()
          }),
        ),
        (
          &[KeywordCycle],
          SyntaxDispatchEntry::handler(20, |context| {
            context.parse_cte_cycle_clause::<OracleDialect>()
          }),
        ),
      ])
      .extend_alter_objects(&[(
        &[KeywordSession],
        SyntaxDispatchEntry::handler(1, |context| {
          super::handlers::parse_oracle_alter_session(context)
        }),
      )])
      .extend_column_constraints(&[(
        &[
          KeywordGenerated,
          KeywordBy,
          KeywordDefault,
          KeywordOn,
          KeywordNull,
          KeywordAs,
          KeywordIdentity,
        ],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_column_identity_constraint::<OracleDialect>()
        }),
      )])
      .extend_create_index_prefix_modifiers(&[(
        &[KeywordBitmap],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_index_type_modifier::<OracleDialect>(1)
        }),
      )])
      .extend_create_index_post_body_properties(&[
        (
          &[KeywordFrom],
          SyntaxDispatchEntry::handler(5, OracleDialect::parse_from_clause),
        ),
        (
          &[KeywordReverse],
          SyntaxDispatchEntry::keyword(40),
        ),
        (
          &[KeywordTablespace],
          SyntaxDispatchEntry::handler(40, |context| {
            super::handlers::parse_oracle_index_tablespace_or_parallel(context)
          }),
        ),
        (
          &[KeywordOnline],
          SyntaxDispatchEntry::keyword(40),
        ),
        (
          &[KeywordParallel],
          SyntaxDispatchEntry::handler(40, |context| {
            super::handlers::parse_oracle_index_tablespace_or_parallel(context)
          }),
        ),
      ])
      .extend_create_view_post_name_properties(&[(
        &[KeywordRefresh],
        SyntaxDispatchEntry::handler(10, |context| {
          super::handlers::parse_oracle_mview_refresh(context)
        }),
      )])
      .extend_create_table_post_schema_properties(&[(
        &[KeywordPartitionBy],
        SyntaxDispatchEntry::handler(1, |context| {
          super::handlers::parse_oracle_partition_by_property(context)
        }),
      )])
      .extend_create_table_post_body_properties(&[(
        &[KeywordPartitionBy],
        SyntaxDispatchEntry::handler(1, |context| {
          super::handlers::parse_oracle_partition_by_property(context)
        }),
      )])
      .extend_insert_post_body_clauses(&[(
        &[KeywordLog],
        SyntaxDispatchEntry::handler(10, |context| {
          super::handlers::parse_oracle_insert_log_errors(context)
        }),
      )])
      .extend_merge_when_actions(&[(
        &[KeywordUpdate],
        SyntaxDispatchEntry::handler(10, |context| {
          super::handlers::parse_oracle_merge_update(context)
        }),
      )])
      .with_postfix_operator_precedence({
        let mut map = base.postfix_operator_precedence.clone();
        map.insert(
          KeywordKeep,
          PostfixOperator::handler(100, |context, _| {
            super::handlers::parse_oracle_keep_expression(context)
          }),
        );
        map
      })
      .with_table_alias_tokens({
        let mut set = base.table_alias_tokens;
        set.remove(KeywordModel);
        set
      })
      .build()
  });
