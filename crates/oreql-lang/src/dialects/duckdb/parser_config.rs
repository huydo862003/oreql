use std::sync::LazyLock;

use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::DuckdbDialect;
use crate::types::{
  InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry, SyntaxKindMap, SyntaxKindSet,
};

pub static DUCKDB_PARSER_CONFIG: LazyLock<DialectParserConfig<DuckdbDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<DuckdbDialect>::default();
    DialectParserConfig::builder()
      // DuckDB custom table expression parser (adds VALUES, RANGE, GENERATE_SERIES as table sources)
      .with_table_expression_handler(Some(
        super::handlers::parse_duckdb_table_expression,
      ))
      // Extend infix operators: add %, DStar (**), DSlash (//), DPipe (||), DLt (<<), DGt (>>), AT TIME ZONE
      .with_infix_operators(base.infix_operators.extend(&[
        (
          &[OreqlSyntaxKind::Percent],
          InfixOperator::left(90),
        ),
        (
          &[OreqlSyntaxKind::DStar],
          InfixOperator::left(95),
        ),
        (
          &[OreqlSyntaxKind::DSlash],
          InfixOperator::left(90),
        ),
        (
          &[OreqlSyntaxKind::DPipe],
          InfixOperator::left(80),
        ),
        (
          &[OreqlSyntaxKind::DLt],
          InfixOperator::left(75),
        ),
        (
          &[OreqlSyntaxKind::DGt],
          InfixOperator::left(75),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAt,
            OreqlSyntaxKind::KeywordTime,
            OreqlSyntaxKind::KeywordZone,
          ],
          InfixOperator::handler(90, super::handlers::parse_at_time_zone),
        ),
        (
          &[OreqlSyntaxKind::KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<DuckdbDialect>(config)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordNot, OreqlSyntaxKind::KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<DuckdbDialect>(config)
          }),
        ),
        // DuckDB: col ~ 'pattern' regex match operator
        (
          &[OreqlSyntaxKind::Tilde],
          InfixOperator::left(50),
        ),
        // DuckDB: (expr) DAY TO SECOND interval qualifier postfix
        (
          &[OreqlSyntaxKind::KeywordYear],
          InfixOperator::handler(
            1,
            super::handlers::parse_duckdb_interval_qualifier,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordMonth],
          InfixOperator::handler(
            1,
            super::handlers::parse_duckdb_interval_qualifier,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordDay],
          InfixOperator::handler(
            1,
            super::handlers::parse_duckdb_interval_qualifier,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordHour],
          InfixOperator::handler(
            1,
            super::handlers::parse_duckdb_interval_qualifier,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordMinute],
          InfixOperator::handler(
            1,
            super::handlers::parse_duckdb_interval_qualifier,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordSecond],
          InfixOperator::handler(
            1,
            super::handlers::parse_duckdb_interval_qualifier,
          ),
        ),
      ]))
      // Override postfix operators to add slice support for LBracket
      .with_postfix_operator_precedence({
        let map: SyntaxKindMap<PostfixOperator> = [
          (
            OreqlSyntaxKind::Arrow,
            PostfixOperator::new(10),
          ),
          (
            OreqlSyntaxKind::FatArrow,
            PostfixOperator::new(10),
          ),
          (
            OreqlSyntaxKind::LParen,
            PostfixOperator::new(100),
          ),
          (
            OreqlSyntaxKind::LBracket,
            PostfixOperator {
              precedence: 100,
              parse_fn: Some(super::handlers::parse_subscript_or_slice),
            },
          ),
        ]
        .into_iter()
        .collect();
        map
      })
      // Add DuckDB-specific expression prefix atoms
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          &[OreqlSyntaxKind::LBracket],
          PrefixOperator::handler(
            0,
            super::handlers::parse_list_expression,
          ),
        ),
        (
          &[OreqlSyntaxKind::LBrace],
          PrefixOperator::handler(0, super::handlers::parse_struct_literal),
        ),
        (
          &[OreqlSyntaxKind::Variable],
          PrefixOperator::handler(
            0,
            super::handlers::parse_variable_placeholder,
          ),
        ),
        // MAP {'a': 1} map literal
        (
          &[OreqlSyntaxKind::KeywordMap],
          PrefixOperator::handler(
            0,
            super::handlers::parse_duckdb_map_literal,
          ),
        ),
        // #1 hash ordinal reference in ORDER BY
        (
          &[OreqlSyntaxKind::Hash],
          PrefixOperator::handler(
            0,
            super::handlers::parse_duckdb_hash_ordinal,
          ),
        ),
        // *expr column unpack operator (e.g. fn(*COLUMNS(*)))
        (
          &[OreqlSyntaxKind::Star],
          PrefixOperator::handler(
            0,
            super::handlers::parse_duckdb_star_unpack,
          ),
        ),
      ]))
      // Extend SELECT post-FROM clauses with USING SAMPLE
      // TABLESAMPLE is handled by the base table_expression_postfixes dispatch
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[(
        &[
          OreqlSyntaxKind::KeywordUsing,
          OreqlSyntaxKind::KeywordSample,
        ],
        SyntaxDispatchEntry::handler(
          5,
          super::handlers::parse_using_sample_clause,
        ),
      )]))
      // Add DuckDB statements: ATTACH, DETACH, INSTALL, PIVOT, UNPIVOT
      .with_statements(base.statements.extend(&[
        (
          &[OreqlSyntaxKind::KeywordAttach],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_attach_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordDetach],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_detach_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordInstall],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_install_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordLoad],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_load_extension_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordCopy],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_copy_statement),
        ),
        (
          &[OreqlSyntaxKind::KeywordPivot],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_pivot_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordUnpivot],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_unpivot_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordCheckpoint],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_checkpoint_statement,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordForce,
            OreqlSyntaxKind::KeywordCheckpoint,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_force_checkpoint_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordPragma],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_pragma_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordSummarize],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_summarize_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordReset],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_reset_statement,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordExport,
            OreqlSyntaxKind::KeywordDatabase,
          ],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_export_database_statement,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordImport,
            OreqlSyntaxKind::KeywordDatabase,
          ],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_import_database_statement,
          ),
        ),
      ]))
      // DuckDB CREATE TYPE: STRUCT(fields) and UNION(variants)
      .with_create_type_as_forms(base.create_type_as_forms.extend(&[
        (
          &[OreqlSyntaxKind::KeywordStruct],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_create_type_as_struct,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordUnion],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_create_type_as_union,
          ),
        ),
      ]))
      // Add MACRO and SECRET to creatable objects
      .with_creatable_objects(base.creatable_objects.extend(&[
        (
          &[OreqlSyntaxKind::KeywordMacro],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_create_macro),
        ),
        (
          &[OreqlSyntaxKind::KeywordSecret],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_create_secret),
        ),
      ]))
      // DuckDB: SELECT * RENAME (col AS alias [, ...])
      .with_select_star_modifiers(base.select_star_modifiers.extend(&[(
        &[OreqlSyntaxKind::KeywordRename],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_select_rename_modifier::<DuckdbDialect>()
        }),
      )]))
      // Allow OR REPLACE on views and tables
      .with_create_view_prefix_modifiers(
        base.create_view_prefix_modifiers.extend(&[(
          &[OreqlSyntaxKind::KeywordOr, OreqlSyntaxKind::KeywordReplace],
          SyntaxDispatchEntry::keyword(1),
        )]),
      )
      // Add POSITIONAL as a valid join kind
      .with_join_kind_keywords({
        let mut set: SyntaxKindSet = base.join_kind_keywords.iter().collect();
        set.insert(OreqlSyntaxKind::KeywordPositional);
        set
      })
      // DuckDB CREATE SEQUENCE: START n (without WITH)
      .extend_create_sequence_properties(&[(
        &[OreqlSyntaxKind::KeywordStart],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_duckdb_sequence_start,
        ),
      )])
      // DuckDB ALTER TABLE/SCHEMA/SEQUENCE: OWNER TO role
      .extend_alter_table_actions(&[
        (
          &[OreqlSyntaxKind::KeywordReset],
          SyntaxDispatchEntry::handler(1, |context| {
            context.builder.start_node();
            context.eat_next_significant_token::<DuckdbDialect>(); // RESET
            context.parse_parenthesized_expression_list::<DuckdbDialect>();
            context
              .builder
              .finish_node(OreqlSyntaxKind::DuckdbAlterTableResetClause);
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordOwner],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_owner_to,
          ),
        ),
      ])
      .extend_alter_object_actions(&[(
        &[OreqlSyntaxKind::KeywordOwner],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_duckdb_owner_to,
        ),
      )])
      // DuckDB GRANT ON ALL ... IN SCHEMA schema: schema-scoped batch grants
      // `ON ALL TABLES|SEQUENCES|VIEWS|FUNCTIONS IN SCHEMA schema`
      .with_grant_target_kinds(base.grant_target_kinds.extend(&[
        (
          &[OreqlSyntaxKind::KeywordAll, OreqlSyntaxKind::KeywordTables],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAll,
            OreqlSyntaxKind::KeywordSequences,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordAll, OreqlSyntaxKind::KeywordViews],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAll,
            OreqlSyntaxKind::KeywordFunctions,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
      ]))
      // DuckDB DROP MACRO [TABLE] name
      .with_drop_objects(base.drop_objects.extend(&[
        (
          &[OreqlSyntaxKind::KeywordMacro],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_drop_macro,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordMacro, OreqlSyntaxKind::KeywordTable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_drop_macro_table,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordSecret],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_drop_secret),
        ),
      ]))
      // ALTER USER/ROLE post-name: extends base (RENAME TO, IDENTIFIED BY) with DuckDB options
      .with_alter_user_properties(base.alter_user_properties.extend(&[
        (
          &[OreqlSyntaxKind::KeywordWith],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Identifier],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::String],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Number],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordNull],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      .with_alter_role_properties(base.alter_role_properties.extend(&[
        (
          &[OreqlSyntaxKind::KeywordWith],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Identifier],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::String],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Number],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordNull],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      .with_data_type_keywords(base.data_type_keywords | OreqlSyntaxKind::KeywordUnion)
      // DuckDB: INSERT INTO t BY NAME/POSITION SELECT/VALUES
      // DuckDB: allow glob() as a table function in FROM (glob is a keyword but also a TVF)
      .extend_table_expression_prefixes(&[(
        &[OreqlSyntaxKind::KeywordGlob],
        SyntaxDispatchEntry::handler(1, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<DuckdbDialect>(); // glob
          DuckdbDialect::parse_function_call_args(context);
          context.builder.finish_node(OreqlSyntaxKind::CallExpression);
        }),
      )])
      .extend_table_expression_postfixes(&[(
        &[
          OreqlSyntaxKind::KeywordWith,
          OreqlSyntaxKind::KeywordOrdinality,
        ],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_duckdb_with_ordinality_postfix,
        ),
      )])
      .with_insert_pre_body_clauses(base.insert_pre_body_clauses.extend(&[(
        &[OreqlSyntaxKind::KeywordBy],
        SyntaxDispatchEntry::unique_handler(5, |context| {
          let next = context.peek_nth_significant_token::<DuckdbDialect>(1).kind;
          if next == OreqlSyntaxKind::KeywordPosition {
            context.builder.start_node();
            context.eat_next_significant_token::<DuckdbDialect>(); // BY
            context.eat_next_significant_token::<DuckdbDialect>(); // POSITION
            context
              .builder
              .finish_node(OreqlSyntaxKind::DuckdbInsertByPositionClause);
          } else {
            // BY NAME (NAME is an identifier)
            context.builder.start_node();
            context.eat_next_significant_token::<DuckdbDialect>(); // BY
            context.eat_next_significant_token::<DuckdbDialect>(); // NAME
            context
              .builder
              .finish_node(OreqlSyntaxKind::DuckdbInsertByNameClause);
          }
        }),
      )]))
      .with_allowed_unquoted_identifier_tokens(
        base.allowed_unquoted_identifier_tokens
          | OreqlSyntaxKind::KeywordYear
          | OreqlSyntaxKind::KeywordMonth
          | OreqlSyntaxKind::KeywordDay
          | OreqlSyntaxKind::KeywordHour
          | OreqlSyntaxKind::KeywordMinute
          | OreqlSyntaxKind::KeywordSecond,
      )
      .with_table_alias_tokens(
        base.table_alias_tokens
          - OreqlSyntaxKind::KeywordYear
          - OreqlSyntaxKind::KeywordMonth
          - OreqlSyntaxKind::KeywordDay
          - OreqlSyntaxKind::KeywordHour
          - OreqlSyntaxKind::KeywordMinute
          - OreqlSyntaxKind::KeywordSecond,
      )
      .build()
  });
