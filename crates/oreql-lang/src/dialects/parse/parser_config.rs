use crate::OreqlSyntaxKind;
use crate::OreqlSyntaxKind::*;
use crate::dialects::parse::{
  ColumnConstraintConfig, ColumnGeneratedConstraintConfig, DialectParser, IdentifierConfig,
  KeyConstraintConfig, PropertyEquals, TablePropertyConfig,
};
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry,
  SyntaxDispatchTable, SyntaxKindMap, SyntaxKindSet,
};

oreql_macros::define_dialect_config! {
  pub struct DialectParserConfig<D: DialectParser> {
    /* Expression config */

    pub infix_operators: DispatchTable<InfixOperator> = DispatchTable::from_entries(&[
      // Symbol operators
      (&[ColonEq],    InfixOperator::right(10)),
      (&[KeywordOr],  InfixOperator::left(20)),
      (&[KeywordAnd], InfixOperator::left(30)),
      (&[Eq],         InfixOperator::left(40)),
      (&[Neq],        InfixOperator::left(40)),
      (&[NullSafeEq], InfixOperator::left(40)),
      (&[Gt],         InfixOperator::left(60)),
      (&[Gte],        InfixOperator::left(60)),
      (&[Lt],         InfixOperator::left(60)),
      (&[Lte],        InfixOperator::left(60)),
      (&[Amp],        InfixOperator::left(70)),
      (&[Caret],      InfixOperator::left(70)),
      (&[Pipe],       InfixOperator::left(70)),
      (&[Minus],      InfixOperator::left(80)),
      (&[Plus],       InfixOperator::left(80)),
      (&[KeywordMod],     InfixOperator::left(80)),
      (&[KeywordCollate], InfixOperator::left(95)),
      (&[KeywordDiv], InfixOperator::left(90)),
      (&[LRArrow],    InfixOperator::left(90)),
      (&[Slash],      InfixOperator::left(90)),
      (&[Star],       InfixOperator::left(90)),
      (&[DotColon],   InfixOperator::handler(120, |context, config| context.parse_type_cast_expression::<D>(config))),
      (&[DColon],     InfixOperator::handler(120, |context, config| context.parse_type_cast_expression::<D>(config))),
      // Keyword infix operators
      (&[KeywordBetween],              InfixOperator::handler(50, |context, config| context.parse_between_expression::<D>(config))),
      (&[KeywordNot, KeywordBetween],  InfixOperator::handler(50, |context, config| context.parse_between_expression::<D>(config))),
      (&[KeywordIn],                   InfixOperator::handler(50, |context, config| context.parse_in_expression::<D>(config))),
      (&[KeywordNot, KeywordIn],       InfixOperator::handler(50, |context, config| context.parse_in_expression::<D>(config))),
      (&[KeywordLike],                 InfixOperator::handler(50, |context, config| context.parse_like_expression::<D>(config))),
      (&[KeywordNot, KeywordLike],     InfixOperator::handler(50, |context, config| context.parse_like_expression::<D>(config))),
      (&[KeywordIlike],                InfixOperator::handler(50, |context, config| context.parse_ilike_expression::<D>(config))),
      (&[KeywordNot, KeywordIlike],    InfixOperator::handler(50, |context, config| context.parse_ilike_expression::<D>(config))),
      (&[KeywordRlike],                InfixOperator::handler(50, |context, config| context.parse_rlike_expression::<D>(config))),
      (&[KeywordNot, KeywordRlike],    InfixOperator::handler(50, |context, config| context.parse_rlike_expression::<D>(config))),
      (&[KeywordGlob],                 InfixOperator::handler(50, |context, config| context.parse_glob_expression::<D>(config))),
      (&[KeywordNot, KeywordGlob],     InfixOperator::handler(50, |context, config| context.parse_glob_expression::<D>(config))),
      (&[KeywordIs],                   InfixOperator::handler(50, |context, config| context.parse_is_expression::<D>(config))),
      (&[KeywordIs, KeywordNot],       InfixOperator::handler(50, |context, config| context.parse_is_expression::<D>(config))),
      (&[KeywordOverlaps],             InfixOperator::handler(50, |context, config| context.parse_overlaps_expression::<D>(config))),
      (&[KeywordSimilarTo],            InfixOperator::handler(50, |context, config| context.parse_similar_to_expression::<D>(config))),
      (&[KeywordNot, KeywordSimilarTo], InfixOperator::handler(50, |context, config| context.parse_similar_to_expression::<D>(config))),
      // Post-call qualifiers (high precedence, bind tightly to preceding expression)
      (&[KeywordFormat],               InfixOperator::handler(110, |context, config| context.parse_format_expression::<D>(config))),
      (&[KeywordFilter],               InfixOperator::handler(110, |context, config| context.parse_filter_expression::<D>(config))),
      (&[KeywordOver],                 InfixOperator::handler(110, |context, config| context.parse_over_expression::<D>(config))),
      (&[KeywordWithinGroup],               InfixOperator::handler(110, |context, config| context.parse_within_group_expression::<D>(config))),
      (&[KeywordIgnore, KeywordNulls], InfixOperator::handler(110, |context, config| context.parse_postfix_keyword_expression::<D>(config))),
      (&[KeywordRespect, KeywordNulls], InfixOperator::handler(110, |context, config| context.parse_postfix_keyword_expression::<D>(config))),
      (&[KeywordAtTimeZone],           InfixOperator::left(110)),
    ]),

    pub prefix_operator_precedence: SyntaxKindMap<PrefixOperator> = [
      (KeywordNot, PrefixOperator::new(35)),
      (Plus, PrefixOperator::new(90)),
      (Minus, PrefixOperator::new(90)),
      (Tilde, PrefixOperator::new(90)),
    ].into_iter().collect(),

    pub postfix_operator_precedence: SyntaxKindMap<PostfixOperator> = [
      (Arrow, PostfixOperator::new(10)),
      (FatArrow, PostfixOperator::new(10)),
      (LParen, PostfixOperator::new(100)),
      (LBracket, PostfixOperator::new(100)),
    ].into_iter().collect(),

    /* Types */

    pub struct_type_keywords: SyntaxKindSet = [
      KeywordNested,
      KeywordObject,
      KeywordStruct,
      KeywordUnion,
    ].into_iter().collect(),

    pub nested_type_keywords: SyntaxKindSet = fn(struct_type_keywords) {
      let mut set: SyntaxKindSet = [
        KeywordArray,
        KeywordList,
        KeywordLowcardinality,
        KeywordMap,
        KeywordNullable,
        KeywordRange,
      ].into_iter().collect();
      set |= *struct_type_keywords;
      set
    },

    pub enum_type_keywords: SyntaxKindSet = [
      KeywordDynamic,
      KeywordEnum,
      KeywordEnum8,
      KeywordEnum16,
    ].into_iter().collect(),

    pub aggregate_type_keywords: SyntaxKindSet = [
      KeywordAggregateFunction,
      KeywordSimpleAggregateFunction,
    ].into_iter().collect(),

    pub data_type_keywords: SyntaxKindSet = fn(enum_type_keywords, nested_type_keywords, aggregate_type_keywords) {
      let mut set: SyntaxKindSet = [
        KeywordBit,
        KeywordBoolean,
        KeywordTinyint,
        KeywordUtinyint,
        KeywordSmallint,
        KeywordUsmallint,
        KeywordInt,
        KeywordUint,
        KeywordMediumint,
        KeywordUmediumint,
        KeywordBigint,
        KeywordUbigint,
        KeywordBignum,
        KeywordInt128,
        KeywordUint128,
        KeywordInt256,
        KeywordUint256,
        KeywordSerial,
        KeywordSmallserial,
        KeywordBigserial,
        KeywordFloat,
        KeywordDouble,
        KeywordUdouble,
        KeywordDecimal,
        KeywordDecimal32,
        KeywordDecimal64,
        KeywordDecimal128,
        KeywordDecimal256,
        KeywordDecfloat,
        KeywordUdecimal,
        KeywordBigdecimal,
        KeywordMoney,
        KeywordSmallmoney,
        KeywordChar,
        KeywordNchar,
        KeywordVarchar,
        KeywordNvarchar,
        KeywordBpchar,
        KeywordFixedstring,
        KeywordText,
        KeywordTinytext,
        KeywordMediumtext,
        KeywordLongtext,
        KeywordBinary,
        KeywordVarbinary,
        KeywordBlob,
        KeywordTinyblob,
        KeywordMediumblob,
        KeywordLongblob,
        KeywordImage,
        KeywordDate,
        KeywordDate32,
        KeywordYear,
        KeywordTime,
        KeywordTimetz,
        KeywordTimeNs,
        KeywordDatetime,
        KeywordDatetime2,
        KeywordDatetime64,
        KeywordSmalldatetime,
        KeywordTimestamp,
        KeywordTimestampS,
        KeywordTimestampMs,
        KeywordTimestampNs,
        KeywordTimestamptz,
        KeywordTimestampltz,
        KeywordTimestampntz,
        KeywordInterval,
        KeywordInt4range,
        KeywordInt4multirange,
        KeywordInt8range,
        KeywordInt8multirange,
        KeywordNumrange,
        KeywordNummultirange,
        KeywordTsrange,
        KeywordTsmultirange,
        KeywordTstzrange,
        KeywordTstzmultirange,
        KeywordDaterange,
        KeywordDatemultirange,
        KeywordJson,
        KeywordJsonb,
        KeywordXml,
        KeywordUuid,
        KeywordHstore,
        KeywordSuper,
        KeywordVariant,
        KeywordVector,
        KeywordVoid,
        KeywordRowversion,
        KeywordPseudoType,
        KeywordUserdefined,
        KeywordObjectIdentifier,
        KeywordUnknown,
        KeywordNothing,
        KeywordNull,
        KeywordName,
        KeywordTdigest,
        KeywordHllsketch,
        KeywordGeography,
        KeywordGeographypoint,
        KeywordGeometry,
        KeywordPoint,
        KeywordRing,
        KeywordLinestring,
        KeywordMultilinestring,
        KeywordPolygon,
        KeywordMultipolygon,
        KeywordInet,
        KeywordIpaddress,
        KeywordIpprefix,
        KeywordIpv4,
        KeywordIpv6,
      ].into_iter().collect();
      set |= *enum_type_keywords;
      set |= *nested_type_keywords;
      set |= *aggregate_type_keywords;
      set
    },

    /* Subquery */
    pub subquery_predicate_keywords: SyntaxKindSet = [
      KeywordAny,
      KeywordAll,
      KeywordExists,
      KeywordSome,
    ].into_iter().collect(),

    /* DML config */

    /* SELECT */

    // Modifiers immediately after SELECT: DISTINCT [ON (...)], ALL, TOP n [PERCENT] [WITH TIES]
    pub select_clause_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordDistinct], SyntaxDispatchEntry::handler(10, |context| context.parse_select_distinct_modifier::<D>())),
      (&[KeywordAll],      SyntaxDispatchEntry::handler(10, |context| context.parse_select_all_modifier::<D>())),
      (&[KeywordTop],      SyntaxDispatchEntry::handler(20, |context| context.parse_select_top_modifier::<D>())),
    ]),

    // Star-item modifiers: `* EXCEPT (cols)`, `* EXCLUDE (cols)`, `* REPLACE (expr AS col)`
    pub select_star_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordExcept],  SyntaxDispatchEntry::handler(10, |context| context.parse_select_except_modifier::<D>())),
      (&[KeywordExclude], SyntaxDispatchEntry::handler(10, |context| context.parse_select_except_modifier::<D>())),
      (&[KeywordReplace], SyntaxDispatchEntry::handler(20, |context| context.parse_select_replace_modifier::<D>())),
    ]),

    // Trailing clauses after set operations (`UNION` / `INTERSECT` / `EXCEPT`)
    pub set_operation_post_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOrderBy], SyntaxDispatchEntry::handler(60, D::parse_order_by_clause)),
      (&[KeywordLimit],   SyntaxDispatchEntry::handler(70, D::parse_limit_clause)),
      (&[KeywordOffset],  SyntaxDispatchEntry::handler(75, D::parse_offset_clause)),
      (&[KeywordFetch],   SyntaxDispatchEntry::handler(80, D::parse_fetch_clause)),
      (&[KeywordFor],     SyntaxDispatchEntry::handler(85, |context| context.parse_for_update_clause::<D>(&IdentifierConfig {
        allowed_unquoted: &D::parser_config().allowed_unquoted_identifier_tokens,
      }))),
    ]),

    // Table expression prefix forms: `LATERAL (...)`, `UNNEST(...)`
    pub table_expression_prefixes: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordLateral], SyntaxDispatchEntry::handler(10, |context| context.parse_lateral_table_expression::<D>(&D::parser_config().table_expression_prefixes))),
      (&[KeywordUnnest],  SyntaxDispatchEntry::handler(10, |context| context.parse_unnest_table_expression::<D>())),
    ]),

    // Table expression postfix forms: `TABLESAMPLE (...)`, `PIVOT (...)`, `UNPIVOT (...)`
    pub table_expression_postfixes: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTableSample], SyntaxDispatchEntry::handler(10, |context| context.parse_table_sample_postfix::<D>())),
      (&[KeywordPivot],       SyntaxDispatchEntry::handler(10, |context| context.parse_pivot_postfix::<D>())),
      (&[KeywordUnpivot],     SyntaxDispatchEntry::handler(10, |context| context.parse_unpivot_postfix::<D>())),
    ]),

    // Post-FROM clauses dispatched by position (rank enforces clause ordering)
    // Gaps between ranks leave room for dialect-specific clauses (e.g. QUALIFY, WINDOW, PREWHERE)
    pub select_post_from_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWhere],   SyntaxDispatchEntry::handler(10, D::parse_where_clause)),
      (&[KeywordGroupBy], SyntaxDispatchEntry::handler(20, D::parse_group_by_clause)),
      (&[KeywordHaving],  SyntaxDispatchEntry::handler(30, D::parse_having_clause)),
      (&[KeywordWindow],  SyntaxDispatchEntry::handler(40, D::parse_window_clause)),
      (&[KeywordQualify], SyntaxDispatchEntry::handler(50, D::parse_qualify_clause)),
      (&[KeywordOrderBy], SyntaxDispatchEntry::handler(60, D::parse_order_by_clause)),
      (&[KeywordLimit],   SyntaxDispatchEntry::handler(70, D::parse_limit_clause)),
      (&[KeywordOffset],  SyntaxDispatchEntry::handler(75, D::parse_offset_clause)),
      (&[KeywordFetch],   SyntaxDispatchEntry::handler(80, D::parse_fetch_clause)),
      (&[KeywordFor],     SyntaxDispatchEntry::handler(85, |context| context.parse_for_update_clause::<D>(&IdentifierConfig {
        allowed_unquoted: &D::parser_config().allowed_unquoted_identifier_tokens,
      }))),
    ]),

    // Tokens that can serve as bare table aliases (without AS)
    // Excludes clause-starting keywords so `FROM t WHERE` does not parse WHERE as an alias
    pub table_alias_tokens: SyntaxKindSet = fn(allowed_unquoted_identifier_tokens) {
      let mut set = *allowed_unquoted_identifier_tokens;
      set.remove(KeywordWhere);
      set.remove(KeywordGroupBy);
      set.remove(KeywordHaving);
      set.remove(KeywordOrderBy);
      set.remove(KeywordLimit);
      set.remove(KeywordOffset);
      set.remove(KeywordUnion);
      set.remove(KeywordIntersect);
      set.remove(KeywordExcept);
      set.remove(KeywordOn);
      set.remove(KeywordUsing);
      set.remove(KeywordJoin);
      set.remove(KeywordLeft);
      set.remove(KeywordRight);
      set.remove(KeywordFull);
      set.remove(KeywordInner);
      set.remove(KeywordOuter);
      set.remove(KeywordCross);
      set.remove(KeywordNatural);
      set.remove(KeywordAnti);
      set.remove(KeywordSemi);
      set.remove(KeywordStraightJoin);
      set.remove(KeywordAsof);
      set.remove(KeywordWindow);
      set.remove(KeywordQualify);
      set.remove(KeywordFor);
      set.remove(KeywordInto);
      set.remove(KeywordReturning);
      set.remove(KeywordSet);
      set.remove(KeywordValues);
      set.remove(KeywordDefault);
      set.remove(KeywordWhen);
      set.remove(KeywordSelect);
      set.remove(KeywordWith);
      set.remove(KeywordFrom);
      set.remove(KeywordOutput);
      set.remove(KeywordOverriding);
      set.remove(KeywordPivot);
      set.remove(KeywordUnpivot);
      set.remove(KeywordTableSample);
      set.remove(KeywordExclude);
      set.remove(KeywordReplace);
      set
    },

    /* DML (INSERT / UPDATE / DELETE / MERGE) */

    pub insert_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIgnore],                  SyntaxDispatchEntry::keyword(10)),
      (&[KeywordOr],                      SyntaxDispatchEntry::handler(10, |context| context.parse_dml_or_conflict_modifier::<D>())),
      (&[KeywordOverwrite],               SyntaxDispatchEntry::keyword(20)),
      (&[KeywordOverwrite, KeywordTable], SyntaxDispatchEntry::keyword(20)),
    ]),

    pub insert_pre_body_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOverriding], SyntaxDispatchEntry::handler(10, |context| context.parse_insert_overriding_clause::<D>())),
      (&[KeywordOutput],     SyntaxDispatchEntry::handler(20, |context| context.parse_output_clause::<D>())),
    ]),

    pub insert_body_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordValues],                  SyntaxDispatchEntry::handler(10, D::parse_values_clause)),
      (&[KeywordDefault, KeywordValues],  SyntaxDispatchEntry::handler(10, D::parse_values_clause)),
      (&[KeywordSet],                     SyntaxDispatchEntry::handler(10, D::parse_set_clause)),
      (&[KeywordSelect],                  SyntaxDispatchEntry::handler(10, D::parse_dml_query_statement)),
      (&[KeywordWith],                    SyntaxDispatchEntry::handler(10, D::parse_with_statement)),
      (&[LParen],                         SyntaxDispatchEntry::handler(10, |context| context.parse_insert_subquery::<D>())),
    ]),

    pub insert_post_body_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOn, KeywordConflict],                             SyntaxDispatchEntry::handler(10, |context| context.parse_on_conflict_clause::<D>())),
      (&[KeywordOn, KeywordDuplicate, KeywordKey, KeywordUpdate], SyntaxDispatchEntry::handler(10, |context| context.parse_on_duplicate_key_clause::<D>())),
      (&[KeywordReturning],                                       SyntaxDispatchEntry::handler(20, D::parse_returning_clause)),
    ]),

    pub update_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIgnore], SyntaxDispatchEntry::keyword(10)),
      (&[KeywordOr],     SyntaxDispatchEntry::handler(10, |context| context.parse_dml_or_conflict_modifier::<D>())),
      (&[KeywordOnly],   SyntaxDispatchEntry::keyword(20)),
    ]),

    pub update_post_set_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOutput],    SyntaxDispatchEntry::handler(5,  |context| context.parse_output_clause::<D>())),
      (&[KeywordFrom],      SyntaxDispatchEntry::handler(10, D::parse_from_clause)),
      (&[KeywordWhere],     SyntaxDispatchEntry::handler(20, D::parse_where_clause)),
      (&[KeywordOrderBy],   SyntaxDispatchEntry::handler(30, D::parse_order_by_clause)),
      (&[KeywordLimit],     SyntaxDispatchEntry::handler(40, D::parse_limit_clause)),
      (&[KeywordReturning], SyntaxDispatchEntry::handler(50, D::parse_returning_clause)),
    ]),

    pub delete_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIgnore], SyntaxDispatchEntry::keyword(10)),
    ]),

    pub delete_from_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOnly], SyntaxDispatchEntry::keyword(10)),
    ]),

    pub delete_post_from_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOutput],    SyntaxDispatchEntry::handler(5,  |context| context.parse_output_clause::<D>())),
      (&[KeywordUsing],     SyntaxDispatchEntry::handler(10, |context| context.parse_using_clause::<D>())),
      (&[KeywordWhere],     SyntaxDispatchEntry::handler(20, D::parse_where_clause)),
      (&[KeywordOrderBy],   SyntaxDispatchEntry::handler(30, D::parse_order_by_clause)),
      (&[KeywordLimit],     SyntaxDispatchEntry::handler(40, D::parse_limit_clause)),
      (&[KeywordReturning], SyntaxDispatchEntry::handler(50, D::parse_returning_clause)),
    ]),

    pub merge_when_actions: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordUpdate],              SyntaxDispatchEntry::handler(10, |context| context.parse_merge_update_action::<D>())),
      (&[KeywordUpdate, KeywordRow],  SyntaxDispatchEntry::keyword(10)),
      (&[KeywordDelete],              SyntaxDispatchEntry::keyword(10)),
      (&[KeywordInsert],              SyntaxDispatchEntry::handler(10, |context| context.parse_merge_insert_action::<D>())),
      (&[KeywordInsert, KeywordRow],  SyntaxDispatchEntry::keyword(10)),
      (&[KeywordDo, KeywordNothing],  SyntaxDispatchEntry::keyword(10)),
    ]),

    pub merge_post_when_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOutput],    SyntaxDispatchEntry::handler(10, |context| context.parse_output_clause::<D>())),
      (&[KeywordReturning], SyntaxDispatchEntry::handler(10, D::parse_returning_clause)),
    ]),

    pub cte_as_required: bool = true,

    // Modifiers after WITH keyword, e.g. RECURSIVE
    pub with_clause_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRecursive], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Per-CTE modifiers after AS, e.g. NOT MATERIALIZED, MATERIALIZED
    pub cte_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    /* Joins */
    pub join_kind_keywords: SyntaxKindSet = [
      KeywordAnti,
      KeywordCross,
      KeywordInner,
      KeywordOuter,
      KeywordSemi,
      KeywordStraightJoin,
    ].into_iter().collect(),

    pub join_method_keywords: SyntaxKindSet = [
      KeywordAsof,
      KeywordNatural,
    ].into_iter().collect(),

    pub join_side_keywords: SyntaxKindSet = [
      KeywordLeft,
      KeywordRight,
      KeywordFull,
    ].into_iter().collect(),

    /* Functions */
    pub function_tokens: SyntaxKindSet = fn(data_type_keywords, subquery_predicate_keywords) {
      let mut tokens: SyntaxKindSet = [
        KeywordCollate,
        KeywordCommand,
        KeywordConvert,
        KeywordExtract,
        KeywordCurrentDate,
        KeywordCurrentDatetime,
        KeywordCurrentSchema,
        KeywordCurrentTimestamp,
        KeywordCurrentTime,
        KeywordCurrentUser,
        KeywordCurrentCatalog,
        KeywordFilter,
        KeywordFirst,
        KeywordFormat,
        KeywordGet,
        KeywordGlob,
        Identifier,
        KeywordIf,
        KeywordIndex,
        KeywordIsnull,
        KeywordIlike,
        KeywordInsert,
        KeywordLike,
        KeywordLocaltime,
        KeywordLocaltimestamp,
        KeywordMerge,
        KeywordNext,
        KeywordOffset,
        KeywordOverlay,
        KeywordPosition,
        KeywordPrimaryKey,
        KeywordRange,
        KeywordReplace,
        KeywordRlike,
        KeywordRow,
        KeywordSubstring,
        KeywordSessionUser,
        KeywordUnnest,
        KeywordVar,
        KeywordLeft,
        KeywordRight,
        KeywordSequence,
        KeywordDate,
        KeywordDatetime,
        KeywordTable,
        KeywordTimestamp,
        KeywordTimestamptz,
        KeywordTrim,
        KeywordTryCast,
        KeywordSafeCast,
        KeywordTruncate,
        KeywordUtcDate,
        KeywordUtcTime,
        KeywordUtcTimestamp,
        KeywordWindow,
        KeywordXor,
      ].into_iter().collect();
      tokens |= *data_type_keywords;
      tokens |= *subquery_predicate_keywords;
      tokens
    },

    pub allowed_no_paren_function_tokens: SyntaxKindSet = [
      KeywordCurrentDate,
      KeywordCurrentDatetime,
      KeywordCurrentTime,
      KeywordCurrentTimestamp,
      KeywordCurrentUser,
      KeywordLocaltime,
      KeywordLocaltimestamp,
      KeywordCurrentRole,
    ].into_iter().collect(),

    pub expression_prefix_atoms: DispatchTable<PrefixOperator> = DispatchTable::from_entries(&[
      (&[KeywordCase],      PrefixOperator::handler(0, |context, config| context.parse_case_expression::<D>(config))),
      (&[KeywordCast],      PrefixOperator::handler(0, |context, config| context.parse_cast_expression::<D>(config))),
      (&[KeywordTryCast],   PrefixOperator::handler(0, |context, config| context.parse_try_cast_expression::<D>(config))),
      (&[KeywordSafeCast],  PrefixOperator::handler(0, |context, config| context.parse_try_cast_expression::<D>(config))),
      (&[KeywordExists],    PrefixOperator::handler(0, |context, config| context.parse_exists_expression::<D>(config))),
      (&[KeywordAny],       PrefixOperator::handler(0, |context, config| context.parse_quantified_expression::<D>(config, OreqlSyntaxKind::AnyExpression))),
      (&[KeywordSome],      PrefixOperator::handler(0, |context, config| context.parse_quantified_expression::<D>(config, OreqlSyntaxKind::SomeExpression))),
      (&[KeywordAll],       PrefixOperator::handler(0, |context, config| context.parse_quantified_expression::<D>(config, OreqlSyntaxKind::AllExpression))),
      (&[KeywordInterval],  PrefixOperator::handler(0, |context, config| context.parse_interval_literal::<D>(config))),
      (&[KeywordDate],      PrefixOperator::handler(0, |context, config| context.parse_typed_literal::<D>(config, OreqlSyntaxKind::DateLiteral))),
      (&[KeywordTime],      PrefixOperator::handler(0, |context, config| context.parse_typed_literal::<D>(config, OreqlSyntaxKind::TimeLiteral))),
      (&[KeywordTimestamp], PrefixOperator::handler(0, |context, config| context.parse_typed_literal::<D>(config, OreqlSyntaxKind::TimestampLiteral))),
      (&[KeywordRow],       PrefixOperator::handler(0, |context, config| context.parse_row_expression::<D>(config))),
      (&[KeywordArray],     PrefixOperator::handler(0, |context, config| context.parse_array_expression::<D>(config))),
      (&[KeywordList],      PrefixOperator::handler(0, |context, config| context.parse_array_expression::<D>(config))),
      (&[KeywordMap],       PrefixOperator::handler(0, |context, config| context.parse_map_expression::<D>(config))),
      (&[KeywordStruct],    PrefixOperator::handler(0, |context, config| context.parse_struct_expression::<D>(config))),
      (&[KeywordExtract],   PrefixOperator::handler(0, |context, config| context.parse_extract_expression::<D>(config))),
      (&[KeywordTrim],      PrefixOperator::handler(0, |context, config| context.parse_trim_expression::<D>(config))),
      (&[KeywordSubstring], PrefixOperator::handler(0, |context, config| context.parse_substring_expression::<D>(config))),
      (&[KeywordPosition],  PrefixOperator::handler(0, |context, config| context.parse_position_expression::<D>(config))),
      (&[KeywordOverlay],   PrefixOperator::handler(0, |context, config| context.parse_overlay_expression::<D>(config))),
      (&[KeywordConvert],   PrefixOperator::handler(0, |context, config| context.parse_convert_expression::<D>(config))),
      (&[KeywordMatch],     PrefixOperator::handler(0, |context, config| context.parse_match_against_expression::<D>(config))),
    ]),

    /* Identifiers */
    pub allowed_unquoted_identifier_tokens: SyntaxKindSet = fn(
      alterable_object_keywords,
      database_object_keywords,
      subquery_predicate_keywords,
      data_type_keywords,
      allowed_no_paren_function_tokens,
    ) {
      let mut set: SyntaxKindSet = [
        Identifier,
        KeywordAll,
        KeywordAnalyze,
        KeywordAnti,
        KeywordApply,
        KeywordAsc,
        KeywordAsof,
        KeywordAutoIncrement,
        KeywordBegin,
        KeywordBpchar,
        KeywordCache,
        KeywordCase,
        KeywordCollate,
        KeywordComment,
        KeywordCommit,
        KeywordConstraint,
        KeywordCopy,
        KeywordData,
        KeywordDeep,
        KeywordOf,
        KeywordAt,
        KeywordBefore,
        KeywordCharset,
        KeywordConflict,
        KeywordDeferrable,
        KeywordDeferred,
        KeywordEnforced,
        KeywordEngine,
        KeywordEvent,
        KeywordExclude,
        KeywordForeign,
        KeywordFulltext,
        KeywordHybrid,
        KeywordImmediate,
        KeywordInclude,
        KeywordInherit,
        KeywordInherits,
        KeywordInitially,
        KeywordInvisible,
        KeywordLocation,
        KeywordNulls,
        KeywordOptions,
        KeywordPreserve,
        KeywordRowFormat,
        KeywordRowid,
        KeywordShared,
        KeywordSpatial,
        KeywordStrict,
        KeywordTablespace,
        KeywordTblproperties,
        KeywordTo,
        KeywordVisible,
        KeywordWithout,
        KeywordCube,
        KeywordCurrentSchema,
        KeywordDefault,
        KeywordDelete,
        KeywordDesc,
        KeywordDescribe,
        KeywordDictionary,
        KeywordDiv,
        KeywordEnd,
        KeywordExecute,
        KeywordEscape,
        KeywordFalse,
        KeywordFirst,
        KeywordFilter,
        KeywordFinal,
        KeywordFormat,
        KeywordAttach,
        KeywordCommand,
        KeywordDetach,
        KeywordExport,
        KeywordFile,
        KeywordGet,
        KeywordGlobal,
        KeywordInout,
        KeywordIsnull,
        KeywordKeep,
        KeywordKill,
        KeywordLocal,
        KeywordLock,
        KeywordOperator,
        KeywordOrdinality,
        KeywordOverwrite,
        KeywordPut,
        KeywordRefresh,
        KeywordRename,
        KeywordSettings,
        KeywordShallow,
        KeywordClone,
        KeywordStream,
        KeywordVar,
        KeywordVolatile,
        KeywordFull,
        KeywordInterval,
        KeywordLeft,
        KeywordLimit,
        KeywordLoad,
        KeywordMatch,
        KeywordMerge,
        KeywordNatural,
        KeywordNext,
        KeywordOffset,
        KeywordOver,
        KeywordOverlaps,
        KeywordPartition,
        KeywordPercent,
        KeywordPivot,
        KeywordPragma,
        KeywordRange,
        KeywordRecursive,
        KeywordReferences,
        KeywordReplace,
        KeywordRight,
        KeywordRollup,
        KeywordRow,
        KeywordRows,
        KeywordSemi,
        KeywordSet,
        KeywordShow,
        KeywordStreamlit,
        KeywordTemporary,
        KeywordTop,
        KeywordTrue,
        KeywordTruncate,
        KeywordUnique,
        KeywordUnnest,
        KeywordUnpivot,
        KeywordUpdate,
        KeywordUse,
        KeywordWindow,
        KeywordWithinGroup,
        KeywordDo,
        KeywordDuplicate,
        KeywordMatched,
        KeywordNothing,
        KeywordTarget,
        KeywordTies,
        KeywordOutput,
        KeywordOverriding,
        KeywordSystem,
        KeywordUser,
        KeywordValue,
      ].into_iter().collect();
      set |= *alterable_object_keywords;
      set |= *database_object_keywords;
      set |= *subquery_predicate_keywords;
      set |= *data_type_keywords;
      set |= *allowed_no_paren_function_tokens;
      set.remove(KeywordUnion);
      set
    },
    /* Top-level statement dispatch */
    pub statements: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // DDL
      (&[KeywordCreate],   SyntaxDispatchEntry::handler(1, D::parse_create)),
      (&[KeywordReplace],  SyntaxDispatchEntry::handler(1, D::parse_create)),
      (&[KeywordAlter],    SyntaxDispatchEntry::handler(1, D::parse_alter)),
      (&[KeywordDrop],     SyntaxDispatchEntry::handler(1, D::parse_drop)),
      (&[KeywordTruncate], SyntaxDispatchEntry::handler(1, D::parse_truncate)),
      // DML
      (&[KeywordInsert],               SyntaxDispatchEntry::handler(1, D::parse_insert)),
      (&[KeywordReplace, KeywordInto], SyntaxDispatchEntry::handler(1, D::parse_insert)),
      (&[KeywordUpdate],               SyntaxDispatchEntry::handler(1, D::parse_update)),
      (&[KeywordDelete],   SyntaxDispatchEntry::handler(1, D::parse_delete)),
      (&[KeywordMerge],    SyntaxDispatchEntry::handler(1, D::parse_merge)),
      (&[KeywordWith],     SyntaxDispatchEntry::handler(1, D::parse_with_statement)),
      (&[KeywordSelect],   SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[KeywordValues],   SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[KeywordFrom],     SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[LParen],          SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      // DCL
      (&[KeywordGrant],    SyntaxDispatchEntry::handler(1, D::parse_grant)),
      (&[KeywordRevoke],   SyntaxDispatchEntry::handler(1, D::parse_revoke)),
      // TCL
      (&[KeywordBegin],    SyntaxDispatchEntry::handler(1, D::parse_begin)),
      (&[KeywordCommit],   SyntaxDispatchEntry::handler(1, D::parse_commit)),
      (&[KeywordRollback], SyntaxDispatchEntry::handler(1, D::parse_rollback)),
      // Commands
      (&[KeywordCommand],  SyntaxDispatchEntry::handler(1, D::parse_expression_or_command_statement)),
      (&[KeywordExecute],  SyntaxDispatchEntry::handler(1, D::parse_expression_or_command_statement)),
      (&[KeywordFetch],    SyntaxDispatchEntry::handler(1, D::parse_expression_or_command_statement)),
      (&[KeywordShow],     SyntaxDispatchEntry::handler(1, D::parse_expression_or_command_statement)),
    ]),

    /* Entity dispatch for various statements */
    pub top_level_database_object_keywords: SyntaxKindSet = [
      KeywordDatabase,
      KeywordSchema,
      KeywordSequence,
      KeywordTable,
      KeywordView,
      KeywordFileFormat,
      KeywordModel,
      KeywordNamespace,
      KeywordSemanticView,
      KeywordStage,
      KeywordStorageIntegration,
      KeywordStreamlit,
      KeywordTag,
      KeywordWarehouse,
      KeywordDictionary,
      KeywordSink,
      KeywordSource,
    ].into_iter().collect(),

    pub database_object_keywords: SyntaxKindSet = fn(top_level_database_object_keywords) {
      let mut set: SyntaxKindSet = [
        KeywordColumn,
        KeywordConstraint,
        KeywordForeignKey,
        KeywordFunction,
        KeywordIndex,
        KeywordProcedure,
        KeywordTrigger,
        KeywordType,
      ].into_iter().collect();
      set |= *top_level_database_object_keywords;
      set
    },

    pub alterable_object_keywords: SyntaxKindSet = [
      KeywordIndex,
      KeywordTable,
      KeywordView,
      KeywordSession,
    ].into_iter().collect(),

    /* CREATE statement */

    pub creatable_objects: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordDatabase],                  SyntaxDispatchEntry::handler(1, D::parse_create_database)),
      (&[KeywordFunction],                  SyntaxDispatchEntry::handler(1, D::parse_create_function)),
      (&[KeywordTable, KeywordFunction],    SyntaxDispatchEntry::handler(1, D::parse_create_function)),
      (&[KeywordIndex],                     SyntaxDispatchEntry::handler(1, D::parse_create_index)),
      (&[KeywordProcedure],                 SyntaxDispatchEntry::handler(1, D::parse_create_procedure)),
      (&[KeywordSchema],                    SyntaxDispatchEntry::handler(1, D::parse_create_schema)),
      (&[KeywordSequence],                  SyntaxDispatchEntry::handler(1, D::parse_create_sequence)),
      (&[KeywordTable],                     SyntaxDispatchEntry::handler(1, D::parse_create_table)),
      (&[KeywordTrigger],                   SyntaxDispatchEntry::handler(1, D::parse_create_trigger)),
      (&[KeywordConstraint, KeywordTrigger], SyntaxDispatchEntry::handler(1, D::parse_create_trigger)),
      (&[KeywordType],                      SyntaxDispatchEntry::handler(1, D::parse_create_type)),
      (&[KeywordView],                      SyntaxDispatchEntry::handler(1, D::parse_create_view)),
    ]),

    /* CREATE TABLE */

    pub create_table_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // Action modifiers (rank 1)
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordOr, KeywordAlter],   SyntaxDispatchEntry::keyword(1)),
      (&[KeywordOr, KeywordRefresh], SyntaxDispatchEntry::keyword(1)),
      // Row multiplicity & visibility scope (rank 2)
      (&[KeywordMultiset],  SyntaxDispatchEntry::keyword(2)),
      (&[KeywordSet],       SyntaxDispatchEntry::keyword(2)),
      (&[KeywordGlobal],    SyntaxDispatchEntry::keyword(2)),
      (&[KeywordLocal],     SyntaxDispatchEntry::keyword(2)),
      (&[KeywordPrivate],   SyntaxDispatchEntry::keyword(2)),
      (&[KeywordShared],    SyntaxDispatchEntry::keyword(2)),
      // Storage / persistence / table-kind modifiers (rank 3)
      (&[KeywordDynamic],   SyntaxDispatchEntry::keyword(3)),
      (&[KeywordEvent],     SyntaxDispatchEntry::keyword(3)),
      (&[KeywordExternal],  SyntaxDispatchEntry::keyword(3)),
      (&[KeywordForeign],   SyntaxDispatchEntry::keyword(3)),
      (&[KeywordHybrid],    SyntaxDispatchEntry::keyword(3)),
      (&[KeywordIceberg],   SyntaxDispatchEntry::keyword(3)),
      (&[KeywordStreaming], SyntaxDispatchEntry::keyword(3)),
      (&[KeywordTemp],      SyntaxDispatchEntry::keyword(3)),
      (&[KeywordTemporary], SyntaxDispatchEntry::keyword(3)),
      (&[KeywordTransient], SyntaxDispatchEntry::keyword(3)),
      (&[KeywordUnlogged],  SyntaxDispatchEntry::keyword(3)),
      (&[KeywordVirtual],   SyntaxDispatchEntry::keyword(3)),
      (&[KeywordVolatile],  SyntaxDispatchEntry::keyword(3)),
    ]),

    pub create_table_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Post-name properties, e.g `OF type_name`, `PARTITION OF parent`, BigQuery `OPTIONS(...)`, Trino `WITH(...)`, `PARTITION BY`, `CLUSTER BY`
    pub create_table_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOf],                   SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_of::<D>())),
      (&[KeywordPartition, KeywordOf], SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_partition_of::<D>())),
      (&[KeywordOptions],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(OptionsProperty, 1, PropertyEquals::None)))),
      (&[KeywordWith, LParen],         SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(WithProperty, 1, PropertyEquals::None)))),
      (&[KeywordPartitionBy],          SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(PartitionByProperty, 1)))),
      (&[KeywordClusterBy],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(ClusterByProperty, 1)))),
      (&[KeywordComment],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(CommentProperty, 1, PropertyEquals::Optional)))),
    ]),

    // Post-schema properties, e.g `ENGINE=InnoDB`, `WITH(...)`, `OPTIONS(...)`, `INHERITS(...)`, `PARTITION BY`
    pub create_table_post_schema_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordEngine],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(EngineProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordDefault, KeywordCharacterSet], SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 2, PropertyEquals::Optional)))),
      (&[KeywordDefault, KeywordCharset],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 2, PropertyEquals::Optional)))),
      (&[KeywordCharacterSet],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordCharset],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordDefault, KeywordCollate],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CollateProperty, 2, PropertyEquals::Optional)))),
      (&[KeywordCollate],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CollateProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordAutoIncrement],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(AutoIncrementProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordComment],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(CommentProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordRowFormat],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(RowFormatProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordTablespace],                   SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(TablespaceProperty, 1, PropertyEquals::None)))),
      (&[KeywordPartitionBy],                  SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(PartitionByProperty, 1)))),
      (&[KeywordClusterBy],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(ClusterByProperty, 1)))),
      (&[KeywordDistributedBy],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(DistributedByProperty, 1)))),
      (&[KeywordSortBy],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(SortByProperty, 1)))),
      (&[KeywordStored, KeywordAs],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(StoredAsProperty, 2, PropertyEquals::None)))),
      (&[KeywordLocation],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(LocationProperty, 1, PropertyEquals::None)))),
      (&[KeywordTblproperties],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(TablePropertiesProperty, 1, PropertyEquals::None)))),
      (&[KeywordWith, LParen],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(WithProperty, 1, PropertyEquals::None)))),
      (&[KeywordOptions],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(OptionsProperty, 1, PropertyEquals::None)))),
      (&[KeywordOn, KeywordCommit],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_on_commit_property::<D>())),
      (&[KeywordInherits],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_inherits_property::<D>())),
      (&[KeywordUsing],                        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(UsingProperty, 1, PropertyEquals::None)))),
      (&[KeywordWithout, KeywordRowid],        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::flag(WithoutRowidProperty, 2)))),
      (&[KeywordStrict],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::flag(StrictProperty, 1)))),
      (&[KeywordFor, KeywordValues],           SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
      (&[KeywordDefault],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
    ]),

    // CREATE TABLE AS / CTAS / copy clauses
    pub create_table_as_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // Query CTAS (with or without AS)
      (&[KeywordAs],                          SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_as_query::<D>(&D::parser_config().create_table_as_clauses))),
      (&[KeywordSelect],                      SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[KeywordValues],                      SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[KeywordFrom],                        SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[KeywordWith],                        SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[LParen, KeywordSelect],              SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[LParen, KeywordWith],                SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[LParen, LParen],                     SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      // Table / copy forms
      (&[KeywordAs, KeywordTable],            SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_as_table::<D>())),
      (&[KeywordTable],                       SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_as_table::<D>())),
      (&[KeywordLike],                        SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_like::<D>())),
      (&[KeywordClone],                       SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_clone::<D>())),
      (&[KeywordShallow, KeywordClone],       SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_clone::<D>())),
      (&[KeywordDeep, KeywordClone],          SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_clone::<D>())),
      (&[KeywordAs, KeywordClone],            SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_clone::<D>())),
      (&[KeywordAs, KeywordClone, KeywordOf], SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_clone::<D>())),
      (&[KeywordCopy],                        SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_copy::<D>())),
    ]),

    // CTAS (`[AS] SELECT ...`) support
    pub ctas_support: CtasSupport = CtasSupport::ALL,

    // Post-AS properties between `AS` and the CTAS query
    pub create_table_post_as_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Post-body properties, e.g `WITH [NO] DATA`, `ON COMMIT`, `PARTITION BY`, `CLUSTER BY`, `ENGINE=...`
    pub create_table_post_body_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWith, KeywordData],            SyntaxDispatchEntry::keyword(1)),
      (&[KeywordWith, KeywordNo, KeywordData], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordEngine],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(EngineProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordDefault, KeywordCharacterSet], SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 2, PropertyEquals::Optional)))),
      (&[KeywordDefault, KeywordCharset],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 2, PropertyEquals::Optional)))),
      (&[KeywordCharacterSet],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordCharset],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CharacterSetProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordDefault, KeywordCollate],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CollateProperty, 2, PropertyEquals::Optional)))),
      (&[KeywordCollate],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(CollateProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordAutoIncrement],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(AutoIncrementProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordComment],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(CommentProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordRowFormat],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(RowFormatProperty, 1, PropertyEquals::Optional)))),
      (&[KeywordTablespace],                   SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(TablespaceProperty, 1, PropertyEquals::None)))),
      (&[KeywordPartitionBy],                  SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(PartitionByProperty, 1)))),
      (&[KeywordClusterBy],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(ClusterByProperty, 1)))),
      (&[KeywordDistributedBy],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(DistributedByProperty, 1)))),
      (&[KeywordSortBy],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr_list(SortByProperty, 1)))),
      (&[KeywordStored, KeywordAs],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(StoredAsProperty, 2, PropertyEquals::None)))),
      (&[KeywordLocation],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(LocationProperty, 1, PropertyEquals::None)))),
      (&[KeywordTblproperties],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(TablePropertiesProperty, 1, PropertyEquals::None)))),
      (&[KeywordWith, LParen],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(WithProperty, 1, PropertyEquals::None)))),
      (&[KeywordOptions],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::expr(OptionsProperty, 1, PropertyEquals::None)))),
      (&[KeywordOn, KeywordCommit],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_on_commit_property::<D>())),
      (&[KeywordInherits],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_inherits_property::<D>())),
      (&[KeywordUsing],                        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::ident(UsingProperty, 1, PropertyEquals::None)))),
      (&[KeywordWithout, KeywordRowid],        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::flag(WithoutRowidProperty, 2)))),
      (&[KeywordStrict],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig::flag(StrictProperty, 1)))),
      (&[KeywordFor, KeywordValues],           SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
      (&[KeywordDefault],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
    ]),

    // Column-level constraints inside `CREATE TABLE (...)`
    pub column_constraints: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordNot, KeywordNull],                                                 SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::flag(NotNullConstraint, 2, Some(&D::parser_config().constraint_modifiers))))),
      (&[KeywordNull],                                                             SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::flag(NullConstraint, 1, Some(&D::parser_config().constraint_modifiers))))),
      (&[KeywordPrimaryKey],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_primary_key_constraint::<D>(&KeyConstraintConfig::all(&D::parser_config().constraint_modifiers)))),
      (&[KeywordUnique],                                                           SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::flag(UniqueConstraint, 1, Some(&D::parser_config().constraint_modifiers))))),
      (&[KeywordDefault],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::expr(DefaultConstraint, 1, None)))),
      (&[KeywordCheck],                                                            SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::expr(CheckConstraint, 1, Some(&D::parser_config().constraint_modifiers))))),
      (&[KeywordReferences],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_references_constraint::<D>(&D::parser_config().constraint_modifiers))),
      (&[KeywordAutoIncrement],                                                    SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::flag(AutoIncrementConstraint, 1, None)))),
      (&[KeywordIdentity],                                                         SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordAs, KeywordIdentity],                            SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordAlways, KeywordAs, KeywordIdentity],             SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordBy, KeywordDefault, KeywordAs, KeywordIdentity], SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordAs],                                             SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordGenerated, KeywordAlways, KeywordAs],                              SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordGenerated, KeywordBy, KeywordDefault, KeywordAs],                  SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordCollate],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::ident(CollateConstraint, 1)))),
      (&[KeywordComment],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::expr(CommentConstraint, 1, None)))),
      (&[KeywordCharacterSet],                                                     SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::ident(CharacterSetConstraint, 1)))),
      (&[KeywordOn, KeywordUpdate],                                                SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::expr(OnUpdateConstraint, 2, None)))),
      (&[KeywordVisible],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::flag(VisibilityConstraint, 1, None)))),
      (&[KeywordInvisible],                                                        SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::flag(VisibilityConstraint, 1, None)))),
      (&[KeywordOptions],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig::expr(OptionsProperty, 1, None)))),
      (&[KeywordAs, LParen],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_as_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordConstraint],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_named_constraint::<D>(&D::parser_config().column_constraints))),
    ]),

    // Trailing constraint modifiers, e.g `[NOT] DEFERRABLE`, `INITIALLY DEFERRED|IMMEDIATE`, `[NOT] ENFORCED`, `NO INHERIT`, `ON CONFLICT <action>`
    pub constraint_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordDeferrable],                  SyntaxDispatchEntry::keyword(1)),
      (&[KeywordNot, KeywordDeferrable],      SyntaxDispatchEntry::keyword(1)),
      (&[KeywordInitially, KeywordDeferred],  SyntaxDispatchEntry::keyword(1)),
      (&[KeywordInitially, KeywordImmediate], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordEnforced],                    SyntaxDispatchEntry::keyword(1)),
      (&[KeywordNot, KeywordEnforced],        SyntaxDispatchEntry::keyword(1)),
      (&[KeywordNo, KeywordInherit],          SyntaxDispatchEntry::keyword(1)),
      (&[KeywordOn, KeywordConflict],         SyntaxDispatchEntry::handler(1, |context| context.parse_constraint_on_conflict_modifier::<D>())),
    ]),

    // Table-level constraints, inline indexes, and inline `LIKE` inside `CREATE TABLE (...)`
    pub table_constraints: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordLike],       SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_like::<D>())),
      (&[KeywordConstraint], SyntaxDispatchEntry::handler(1, |context| context.parse_table_named_constraint::<D>(&D::parser_config().table_constraints))),
      (&[KeywordPrimaryKey], SyntaxDispatchEntry::handler(1, |context| context.parse_table_primary_key_constraint::<D>(&KeyConstraintConfig::all(&D::parser_config().constraint_modifiers)))),
      (&[KeywordForeignKey], SyntaxDispatchEntry::handler(1, |context| context.parse_table_foreign_key_constraint::<D>(&KeyConstraintConfig::all(&D::parser_config().constraint_modifiers)))),
      (&[KeywordUnique],     SyntaxDispatchEntry::handler(1, |context| context.parse_table_unique_constraint::<D>(&KeyConstraintConfig::all(&D::parser_config().constraint_modifiers)))),
      (&[KeywordCheck],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_check_constraint::<D>(&D::parser_config().constraint_modifiers))),
      (&[KeywordExclude],    SyntaxDispatchEntry::handler(1, |context| context.parse_table_exclude_constraint::<D>(&D::parser_config().constraint_modifiers))),
      (&[KeywordIndex],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_index_definition::<D>(&KeyConstraintConfig::index_all()))),
      (&[KeywordKey],        SyntaxDispatchEntry::handler(1, |context| context.parse_table_index_definition::<D>(&KeyConstraintConfig::index_all()))),
      (&[KeywordFulltext],   SyntaxDispatchEntry::handler(1, |context| context.parse_table_index_definition::<D>(&KeyConstraintConfig::index_all()))),
      (&[KeywordSpatial],    SyntaxDispatchEntry::handler(1, |context| context.parse_table_index_definition::<D>(&KeyConstraintConfig::index_all()))),
    ]),
  }
}

/* CTAS support */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CtasSupport(u8);

impl CtasSupport {
  /// CTAS is not supported
  pub const NONE: Self = Self(0);
  /// `CREATE TABLE t [AS] SELECT ...` (query used in place of a column schema)
  pub const ALLOWED_AS_SCHEMA: Self = Self(1 << 0);
  /// `CREATE TABLE t (cols) [AS] SELECT ...` (query allowed after an explicit column schema)
  pub const ALLOWED_AFTER_SCHEMA: Self = Self(1 << 1);
  /// All CTAS positions supported (`ALLOWED_AS_SCHEMA | ALLOWED_AFTER_SCHEMA`)
  pub const ALL: Self = Self(Self::ALLOWED_AS_SCHEMA.0 | Self::ALLOWED_AFTER_SCHEMA.0);

  /// Whether no CTAS forms are enabled
  #[inline]
  pub const fn is_empty(self) -> bool {
    self.0 == 0
  }

  /// Whether all flags in `other` are set
  #[inline]
  pub const fn contains(self, other: Self) -> bool {
    (self.0 & other.0) == other.0
  }

  /// Combine two flag sets
  #[inline]
  pub const fn union(self, other: Self) -> Self {
    Self(self.0 | other.0)
  }

  /// Remove flags in `other`
  #[inline]
  pub const fn without(self, other: Self) -> Self {
    Self(self.0 & !other.0)
  }
}
