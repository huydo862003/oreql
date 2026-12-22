use crate::OreqlSyntaxKind;
use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig, DialectParser,
  IdentifierConfig, KeyConstraintConfig, ObjectHandlerConfig, ObjectTargetKind, ParserContext,
  PropertyEqMode, PropertyValueKind, TablePropertyConfig,
};
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry,
  SyntaxDispatchTable, SyntaxKindMap, SyntaxKindSet,
};

use super::prec;

oreql_macros::define_dialect_config! {
  pub struct DialectParserConfig<D: DialectParser> {
    /* Expression config */

    pub infix_operators: DispatchTable<InfixOperator> = DispatchTable::from_entries(&[
      // Symbol operators
      (&[ColonEq],    InfixOperator::right(prec::ASSIGN)),
      (&[KeywordOr],  InfixOperator::left(prec::OR)),
      (&[KeywordAnd], InfixOperator::left(prec::AND)),
      (&[Eq],         InfixOperator::left(prec::EQ)),
      (&[DEq],        InfixOperator::left(prec::EQ)),
      (&[Neq],        InfixOperator::left(prec::EQ)),
      (&[LtGt],       InfixOperator::left(prec::EQ)),
      (&[NullSafeEq], InfixOperator::left(prec::EQ)),
      (&[Gt],         InfixOperator::left(prec::CMP)),
      (&[Gte],        InfixOperator::left(prec::CMP)),
      (&[Lt],         InfixOperator::left(prec::CMP)),
      (&[Lte],        InfixOperator::left(prec::CMP)),
      (&[Amp],        InfixOperator::left(prec::BITWISE)),
      (&[Caret],      InfixOperator::left(prec::BITWISE)),
      (&[Pipe],       InfixOperator::left(prec::BITWISE)),
      (&[DPipe],      InfixOperator::left(prec::ADD)),
      (&[Minus],      InfixOperator::left(prec::ADD)),
      (&[Plus],       InfixOperator::left(prec::ADD)),
      (&[KeywordMod],     InfixOperator::left(prec::ADD)),
      (&[KeywordCollate], InfixOperator::left(95)),
      (&[KeywordDiv], InfixOperator::left(prec::MUL)),
      (&[LRArrow],    InfixOperator::left(prec::MUL)),
      (&[Slash],      InfixOperator::left(prec::MUL)),
      (&[Star],       InfixOperator::left(prec::MUL)),
      (&[Dot],        InfixOperator::handler(prec::DOT, |context, config| context.parse_dot_expression::<D>(config))),
      (&[DotColon],   InfixOperator::handler(prec::TYPE_CAST, |context, config| context.parse_type_cast_expression::<D>(config))),
      (&[DColon],     InfixOperator::handler(prec::TYPE_CAST, |context, config| context.parse_type_cast_expression::<D>(config))),
      // Keyword infix operators
      (&[KeywordBetween],              InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_between_expression::<D>(config))),
      (&[KeywordNot, KeywordBetween],  InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_between_expression::<D>(config))),
      (&[KeywordIn],                   InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_in_expression::<D>(config))),
      (&[KeywordNot, KeywordIn],       InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_in_expression::<D>(config))),
      (&[KeywordLike],                 InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_like_expression::<D>(config))),
      (&[KeywordNot, KeywordLike],     InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_like_expression::<D>(config))),
      (&[KeywordDTilde],               InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_like_expression::<D>(config))),
      (&[KeywordIlike],                InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_ilike_expression::<D>(config))),
      (&[KeywordNot, KeywordIlike],    InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_ilike_expression::<D>(config))),
      (&[KeywordDTildeStar],           InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_ilike_expression::<D>(config))),
      (&[KeywordRlike],                InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_rlike_expression::<D>(config))),
      (&[KeywordNot, KeywordRlike],    InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_rlike_expression::<D>(config))),
      (&[KeywordRegexp],              InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_rlike_expression::<D>(config))),
      (&[KeywordNot, KeywordRegexp],  InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_rlike_expression::<D>(config))),
      (&[KeywordGlob],                 InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_glob_expression::<D>(config))),
      (&[KeywordNot, KeywordGlob],     InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_glob_expression::<D>(config))),
      (&[KeywordTTilde],               InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_glob_expression::<D>(config))),
      (&[KeywordIs],                   InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_is_expression::<D>(config))),
      (&[KeywordIs, KeywordNot],       InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_is_expression::<D>(config))),
      (&[KeywordOverlaps],             InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_overlaps_expression::<D>(config))),
      (&[KeywordSimilarTo],            InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_similar_to_expression::<D>(config))),
      (&[KeywordNot, KeywordSimilarTo], InfixOperator::handler(prec::PREDICATE, |context, config| context.parse_similar_to_expression::<D>(config))),
      // Post-call qualifiers (high precedence, bind tightly to preceding expression)
      (&[KeywordFormat],               InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_format_expression::<D>(config))),
      (&[KeywordFilter],               InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_filter_expression::<D>(config))),
      (&[KeywordOver],                 InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_over_expression::<D>(config))),
      (&[KeywordWithinGroup],               InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_within_group_expression::<D>(config))),
      (&[KeywordIgnore, KeywordNulls], InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_postfix_keyword_expression::<D>(config))),
      (&[KeywordRespect, KeywordNulls], InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_postfix_keyword_expression::<D>(config))),
      (&[KeywordAt, KeywordTime, KeywordZone], InfixOperator::handler(prec::POSTFIX, |context, config| context.parse_at_time_zone_expression::<D>(config))),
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

    pub allow_space_separated_struct_fields: bool = false,

    pub struct_type_keywords: SyntaxKindSet = [
      KeywordStruct,
      KeywordUniontype,
    ].into_iter().collect(),

    pub nested_type_keywords: SyntaxKindSet = fn(struct_type_keywords) {
      let mut set: SyntaxKindSet = [
        KeywordArray,
        KeywordList,
        KeywordMap,
      ].into_iter().collect();
      set |= *struct_type_keywords;
      set
    },

    pub enum_type_keywords: SyntaxKindSet = [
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
        KeywordBool,
        KeywordTinyint,
        KeywordInt1,
        KeywordByte,
        KeywordByteint,
        KeywordUtinyint,
        KeywordSmallint,
        KeywordInt2,
        KeywordInt16,
        KeywordShort,
        KeywordUsmallint,
        KeywordInt,
        KeywordInt4,
        KeywordInt32,
        KeywordInteger,
        KeywordUint,
        KeywordUint8,
        KeywordUint16,
        KeywordUint32,
        KeywordUint64,
        KeywordUinteger,
        KeywordMediumint,
        KeywordUmediumint,
        KeywordBigint,
        KeywordInt8,
        KeywordInt64,
        KeywordLong,
        KeywordUbigint,
        KeywordBignum,
        KeywordInt128,
        KeywordHugeint,
        KeywordUint128,
        KeywordUhugeint,
        KeywordInt256,
        KeywordUint256,
        KeywordSerial,
        KeywordSmallserial,
        KeywordBigserial,
        KeywordBfloat16,
        KeywordFloat,
        KeywordFloat4,
        KeywordFloat32,
        KeywordReal,
        KeywordFloat8,
        KeywordFloat64,
        KeywordDouble,
        KeywordDoublePrecision,
        KeywordUdouble,
        KeywordDecimal,
        KeywordDec,
        KeywordNumber,
        KeywordFixed,
        KeywordNumeric,
        KeywordDecimal32,
        KeywordDecimal64,
        KeywordDecimal128,
        KeywordDecimal256,
        KeywordDecfloat,
        KeywordUdecimal,
        KeywordBigdecimal,
        KeywordBignumeric,
        KeywordMoney,
        KeywordSmallmoney,
        KeywordChar,
        KeywordCharacter,
        KeywordNchar,
        KeywordVarchar,
        KeywordVarchar2,
        KeywordCharVarying,
        KeywordCharacterVarying,
        KeywordNvarchar,
        KeywordNvarchar2,
        KeywordBpchar,
        KeywordFixedstring,
        KeywordText,
        KeywordClob,
        KeywordLongvarchar,
        KeywordString,
        KeywordStr,
        KeywordTinytext,
        KeywordMediumtext,
        KeywordLongtext,
        KeywordBinary,
        KeywordBytes,
        KeywordVarbinary,
        KeywordBytea,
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
        KeywordTimestampTz,
        KeywordTimestampltz,
        KeywordTimestampLtz,
        KeywordTimestampntz,
        KeywordTimestampNtz,
        KeywordTimestampNtzNanos,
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
        KeywordUniqueidentifier,
        KeywordDatetimeoffset,
        KeywordHierarchyid,
        KeywordNtext,
        KeywordPseudoType,
        KeywordUserdefined,
        KeywordObjectIdentifier,
        KeywordName,
        KeywordHyperloglog,
        KeywordP4hyperloglog,
        KeywordQdigest,
        KeywordTdigest,
        KeywordVarbyte,
        KeywordHllsketch,
        KeywordGeography,
        KeywordSphericalgeography,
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
        KeywordLowcardinality,
        KeywordNested,
        KeywordNullable,
        KeywordObject,
        KeywordTuple,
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
      (&[KeywordDistinct], SyntaxDispatchEntry::unique_handler(10, |context| context.parse_select_distinct_modifier::<D>())),
      (&[KeywordAll],      SyntaxDispatchEntry::unique_handler(10, |context| context.parse_select_all_modifier::<D>())),
      (&[KeywordTop],      SyntaxDispatchEntry::unique_handler(20, |context| context.parse_select_top_modifier::<D>())),
    ]),

    // Optional TRANSFORM(...) USING 'script' AS (...) handler replacing the item list (Hive/Spark)
    pub select_transform_handler: Option<fn(&mut ParserContext<'_>)> = None,

    // Star-item modifiers: `* EXCEPT (cols)`, `* EXCLUDE (cols)`, `* REPLACE (expr AS col)`
    pub select_star_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordExcept],  SyntaxDispatchEntry::handler(10, |context| context.parse_select_except_modifier::<D>())),
      (&[KeywordExclude], SyntaxDispatchEntry::handler(10, |context| context.parse_select_except_modifier::<D>())),
      (&[KeywordReplace], SyntaxDispatchEntry::handler(20, |context| context.parse_select_replace_modifier::<D>())),
    ]),

    // Trailing clauses after set operations (`UNION` / `INTERSECT` / `EXCEPT`)
    pub set_operation_post_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOrderBy], SyntaxDispatchEntry::unique_handler(60, D::parse_order_by_clause)),
      (&[KeywordLimit],   SyntaxDispatchEntry::unique_handler(70, D::parse_limit_clause)),
      (&[KeywordOffset],  SyntaxDispatchEntry::unique_handler(75, D::parse_offset_clause)),
      (&[KeywordFetch],   SyntaxDispatchEntry::unique_handler(80, D::parse_fetch_clause)),
      (&[KeywordFor],     SyntaxDispatchEntry::unique_handler(85, |context| context.parse_for_update_clause::<D>(&IdentifierConfig {
        allowed_unquoted: &D::parser_config().allowed_unquoted_identifier_tokens,
      }))),
    ]),

    // Clauses between the SELECT list and FROM, e.g `INTO new_table`
    pub select_post_select_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordInto], SyntaxDispatchEntry::unique_handler(10, |context| context.parse_select_into_clause::<D>())),
    ]),

    // Modifiers after UNION / INTERSECT / EXCEPT [ALL|DISTINCT], e.g DuckDB `BY NAME`
    pub set_operation_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // ISO SQL F301: CORRESPONDING [BY (col, ...)] set operation column matching
      (&[KeywordCorresponding], SyntaxDispatchEntry::handler(1, D::parse_corresponding_clause)),
    ]),

    // Items after GROUP BY expressions, e.g `WITH ROLLUP`
    pub group_by_post_items: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Items after ORDER BY expressions, e.g ClickHouse `WITH FILL`
    pub order_by_post_items: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Modifiers after LIMIT expressions, e.g ClickHouse `BY cols`
    pub limit_post_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Modifiers after a data type, e.g `UNSIGNED`, `ZEROFILL`
    pub data_type_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Optional handler replacing the default `parse_data_type` logic entirely
    pub data_type_handler: Option<fn(&mut ParserContext<'_>)> = None,

    // Optional handler replacing the default `parse_data_type_parameters` logic
    pub data_type_parameters_handler: Option<fn(&mut ParserContext<'_>, OreqlSyntaxKind)> = None,

    // Clauses after a CTE body, e.g SQL:2011 `SEARCH ...`, `CYCLE ...`
    pub cte_post_query_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordSearch], SyntaxDispatchEntry::handler(1, |context| context.parse_cte_search_clause::<D>())),
      (&[KeywordCycle],  SyntaxDispatchEntry::handler(2, |context| context.parse_cte_cycle_clause::<D>())),
    ]),

    // Clauses after RETURNING exprs, e.g Oracle `INTO var`
    pub returning_post_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Modifiers after MERGE, e.g `TOP (n)`
    pub merge_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Modifiers after MERGE [INTO], e.g `ONLY`
    pub merge_into_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOnly], SyntaxDispatchEntry::keyword(10)),
    ]),

    // Table expression prefix forms: `LATERAL (...)`, `UNNEST(...)`, `GRAPH TABLE (...)`
    pub table_expression_prefixes: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordLateral],   SyntaxDispatchEntry::handler(10, |context| context.parse_lateral_table_expression::<D>(&D::parser_config().table_expression_prefixes))),
      (&[KeywordUnnest],    SyntaxDispatchEntry::handler(10, |context| context.parse_unnest_table_expression::<D>())),
      // ISO SQL T821: JSON_TABLE as a table-valued function in FROM clause
      (&[KeywordJsonTable], SyntaxDispatchEntry::handler(10, |context| context.parse_json_table::<D>())),
      // ISO SQL:2023 PGQ Part 16: GRAPH TABLE as a table-valued expression in FROM clause
      (&[KeywordGraph, KeywordTable], SyntaxDispatchEntry::handler(10, |context| context.parse_graph_table_expression::<D>())),
    ]),

    // Optional handler replacing the default `parse_table_expression` logic entirely
    pub table_expression_handler: Option<fn(&mut ParserContext<'_>)> = None,

    // Optional handler replacing the default `parse_from_tables` loop logic entirely
    pub from_tables_handler: Option<fn(&mut ParserContext<'_>)> = None,

    // Table expression postfix forms: `TABLESAMPLE (...)`, `PIVOT (...)`, `UNPIVOT (...)`
    pub table_expression_postfixes: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTableSample],              SyntaxDispatchEntry::handler(10, |context| context.parse_table_sample_postfix::<D>())),
      (&[KeywordPivot],                    SyntaxDispatchEntry::handler(10, |context| context.parse_pivot_postfix::<D>())),
      (&[KeywordUnpivot],                  SyntaxDispatchEntry::handler(10, |context| context.parse_unpivot_postfix::<D>())),
      // ISO SQL T002/T003/T004: temporal table time-travel queries
      (&[KeywordFor, KeywordSystemTime],   SyntaxDispatchEntry::handler(10, |context| context.parse_for_system_time_clause::<D>())),
    ]),

    // Trailing clauses inside `TABLESAMPLE (...)`, e.g `REPEATABLE (seed)`
    pub table_sample_post_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRepeatable], SyntaxDispatchEntry::handler(1, |context| context.parse_table_sample_repeatable_clause::<D>())),
    ]),

    // Post-FROM clauses dispatched by position (rank enforces clause ordering)
    // Gaps between ranks leave room for dialect-specific clauses (e.g QUALIFY, WINDOW, PREWHERE)
    pub select_post_from_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWhere],   SyntaxDispatchEntry::unique_handler(10, D::parse_where_clause)),
      (&[KeywordGroupBy], SyntaxDispatchEntry::unique_handler(20, D::parse_group_by_clause)),
      (&[KeywordHaving],  SyntaxDispatchEntry::unique_handler(30, D::parse_having_clause)),
      (&[KeywordWindow],  SyntaxDispatchEntry::unique_handler(40, D::parse_window_clause)),
      (&[KeywordQualify], SyntaxDispatchEntry::unique_handler(50, D::parse_qualify_clause)),
      (&[KeywordOrderBy], SyntaxDispatchEntry::unique_handler(60, D::parse_order_by_clause)),
      (&[KeywordLimit],   SyntaxDispatchEntry::unique_handler(70, D::parse_limit_clause)),
      (&[KeywordOffset],  SyntaxDispatchEntry::unique_handler(75, D::parse_offset_clause)),
      (&[KeywordFetch],   SyntaxDispatchEntry::unique_handler(80, D::parse_fetch_clause)),
      (&[KeywordFor],     SyntaxDispatchEntry::unique_handler(85, |context| context.parse_for_update_clause::<D>(&IdentifierConfig {
        allowed_unquoted: &D::parser_config().allowed_unquoted_identifier_tokens,
      }))),
    ]),

    // Stop tokens for synchronize_select_trailing_tokens
    pub select_trailing_stop_tokens: SyntaxKindSet = [
      RParen,
      KeywordUnion,
      KeywordIntersect,
      KeywordExcept,
      KeywordMinus,
      KeywordReturning,
      KeywordOn,
      KeywordDo,
    ].into_iter().collect(),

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
      set.remove(KeywordDo);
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
      set.remove(KeywordPartition);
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
      (&[KeywordOverriding], SyntaxDispatchEntry::unique_handler(10, |context| context.parse_insert_overriding_clause::<D>())),
      (&[KeywordOutput],     SyntaxDispatchEntry::unique_handler(20, |context| context.parse_output_clause::<D>())),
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
      (&[KeywordOn, KeywordConflict],                             SyntaxDispatchEntry::unique_handler(10, |context| context.parse_on_conflict_clause::<D>())),
      (&[KeywordOn, KeywordDuplicate, KeywordKey, KeywordUpdate], SyntaxDispatchEntry::unique_handler(10, |context| context.parse_on_duplicate_key_clause::<D>())),
      (&[KeywordReturning],                                       SyntaxDispatchEntry::unique_handler(20, D::parse_returning_clause)),
    ]),

    pub update_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIgnore], SyntaxDispatchEntry::keyword(10)),
      (&[KeywordOr],     SyntaxDispatchEntry::handler(10, |context| context.parse_dml_or_conflict_modifier::<D>())),
      (&[KeywordOnly],   SyntaxDispatchEntry::keyword(20)),
    ]),

    // Post-table modifiers in UPDATE, before SET clause, e.g SQLite `INDEXED BY idx`
    pub update_post_table_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    pub update_post_set_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOutput],    SyntaxDispatchEntry::unique_handler(5,  |context| context.parse_output_clause::<D>())),
      (&[KeywordFrom],      SyntaxDispatchEntry::unique_handler(10, D::parse_from_clause)),
      (&[KeywordWhere],     SyntaxDispatchEntry::unique_handler(20, D::parse_where_clause)),
      (&[KeywordOrderBy],   SyntaxDispatchEntry::unique_handler(30, D::parse_order_by_clause)),
      (&[KeywordLimit],     SyntaxDispatchEntry::unique_handler(40, D::parse_limit_clause)),
      (&[KeywordReturning], SyntaxDispatchEntry::unique_handler(50, D::parse_returning_clause)),
    ]),

    pub delete_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIgnore], SyntaxDispatchEntry::keyword(10)),
    ]),

    pub delete_from_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOnly], SyntaxDispatchEntry::keyword(10)),
    ]),

    pub delete_post_from_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOutput],    SyntaxDispatchEntry::unique_handler(5,  |context| context.parse_output_clause::<D>())),
      (&[KeywordUsing],     SyntaxDispatchEntry::unique_handler(10, |context| context.parse_using_clause::<D>())),
      (&[KeywordWhere],     SyntaxDispatchEntry::unique_handler(20, D::parse_where_clause)),
      (&[KeywordOrderBy],   SyntaxDispatchEntry::unique_handler(30, D::parse_order_by_clause)),
      (&[KeywordLimit],     SyntaxDispatchEntry::unique_handler(40, D::parse_limit_clause)),
      (&[KeywordReturning], SyntaxDispatchEntry::unique_handler(50, D::parse_returning_clause)),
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
      (&[KeywordOutput],    SyntaxDispatchEntry::unique_handler(10, |context| context.parse_output_clause::<D>())),
      (&[KeywordReturning], SyntaxDispatchEntry::unique_handler(10, D::parse_returning_clause)),
    ]),

    pub cte_as_required: bool = true,

    // Modifiers after WITH keyword, e.g RECURSIVE
    pub with_clause_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRecursive], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Per-CTE modifiers after AS, e.g NOT MATERIALIZED, MATERIALIZED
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
        KeywordTTilde,
        Identifier,
        KeywordIf,
        KeywordIndex,
        KeywordIsnull,
        KeywordIlike,
        KeywordDTildeStar,
        KeywordInsert,
        KeywordLike,
        KeywordDTilde,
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
        KeywordSystemUser,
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

    // Optional trailing clauses inside function call arguments, e.g `ORDER BY y`, BigQuery `LIMIT n`
    pub function_call_post_args: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOrderBy], SyntaxDispatchEntry::handler(10, D::parse_order_by_clause)),
    ]),

    pub allowed_no_paren_function_tokens: SyntaxKindSet = [
      KeywordCurrentDate,
      KeywordCurrentDatetime,
      KeywordCurrentTime,
      KeywordCurrentTimestamp,
      KeywordCurrentUser,
      KeywordLocaltime,
      KeywordLocaltimestamp,
      KeywordCurrentRole,
      // ISO SQL F411 session context value functions
      KeywordSessionUser,
      KeywordSystemUser,
      KeywordCurrentSchema,
      KeywordCurrentCatalog,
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
      (&[KeywordList, LBracket], PrefixOperator::handler(0, |context, config| context.parse_array_expression::<D>(config))),
      (&[KeywordMap],       PrefixOperator::handler(0, |context, config| context.parse_map_expression::<D>(config))),
      (&[KeywordStruct],    PrefixOperator::handler(0, |context, config| context.parse_struct_expression::<D>(config))),
      (&[KeywordExtract],   PrefixOperator::handler(0, |context, config| context.parse_extract_expression::<D>(config))),
      (&[KeywordTrim],      PrefixOperator::handler(0, |context, config| context.parse_trim_expression::<D>(config))),
      (&[KeywordSubstring], PrefixOperator::handler(0, |context, config| context.parse_substring_expression::<D>(config))),
      (&[KeywordSubstr],    PrefixOperator::handler(0, |context, config| context.parse_substring_expression::<D>(config))),
      (&[KeywordPosition],  PrefixOperator::handler(0, |context, config| context.parse_position_expression::<D>(config))),
      (&[KeywordOverlay],   PrefixOperator::handler(0, |context, config| context.parse_overlay_expression::<D>(config))),
      (&[KeywordConvert],   PrefixOperator::handler(0, |context, config| context.parse_convert_expression::<D>(config))),
      (&[KeywordMatch],     PrefixOperator::handler(0, |context, config| context.parse_match_against_expression::<D>(config))),
      // ISO SQL F402: NEXT VALUE FOR sequence_name
      (&[KeywordNext, KeywordValue], PrefixOperator::handler(0, |context, _config| context.parse_next_value_for_expression::<D>())),
      // ISO SQL:2023 Part 16 PGQ: GRAPH_TABLE (graph_name MATCH ...)
      (&[KeywordGraph],     PrefixOperator::handler(0, |context, _config| context.parse_graph_table_expression::<D>())),
      // ISO SQL F291: UNIQUE (subquery) uniqueness predicate
      (&[KeywordUnique],    PrefixOperator::handler(0, |context, config| D::parse_unique_predicate(context, config))),
      // ISO SQL T011: NORMALIZE(string [, form]) Unicode normalization
      (&[KeywordNormalize], PrefixOperator::handler(0, |context, config| D::parse_normalize_expression(context, config))),
      // ISO SQL T821: JSON scalar/query/existence functions
      (&[KeywordJsonValue],    PrefixOperator::handler(0, |context, _config| context.parse_json_value_expression::<D>())),
      (&[KeywordJsonQuery],    PrefixOperator::handler(0, |context, _config| context.parse_json_query_expression::<D>())),
      (&[KeywordJsonExists],   PrefixOperator::handler(0, |context, _config| context.parse_json_exists_expression::<D>())),
      // ISO SQL T821: JSON constructor functions
      (&[KeywordJsonArray],    PrefixOperator::handler(0, |context, _config| context.parse_json_array_expression::<D>())),
      (&[KeywordJsonObject],   PrefixOperator::handler(0, |context, _config| context.parse_json_object_expression::<D>())),
      // ISO SQL T801/T802: JSON data type constructor - JSON(text [FORMAT JSON] [WITH UNIQUE KEYS])
      (&[KeywordJson, LParen],  PrefixOperator::handler(0, |context, _config| context.parse_json_constructor_expression::<D>())),
      // ISO SQL T821: JSON aggregate functions (prefix so they parse as expressions)
      (&[KeywordJsonArrayagg],   PrefixOperator::handler(0, |context, _config| context.parse_json_arrayagg_expression::<D>())),
      (&[KeywordJsonObjectagg],  PrefixOperator::handler(0, |context, _config| context.parse_json_objectagg_expression::<D>())),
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
        KeywordA,
        KeywordAbort,
        KeywordAbsolute,
        KeywordAccess,
        KeywordAdd,
        KeywordAfter,
        KeywordAll,
        KeywordAlgorithm,
        KeywordAnalyze,
        KeywordAnsiNulls,
        KeywordAnti,
        KeywordApplication,
        KeywordApply,
        KeywordAsc,
        KeywordAsof,
        KeywordAssembly,
        KeywordAsymmetric,
        KeywordAt,
        KeywordAttach,
        KeywordAudit,
        KeywordAuto,
        KeywordAuthorization,
        KeywordAutoIncrement,
        KeywordAvailability,
        KeywordBackup,
        KeywordBackward,
        KeywordBefore,
        KeywordBegin,
        KeywordBitmap,
        KeywordBpchar,
        KeywordBreadth,
        KeywordBroker,
        KeywordBulk,
        KeywordCache,
        KeywordCall,
        KeywordCase,
        KeywordCascaded,
        KeywordCatch,
        KeywordCertificate,
        KeywordChange,
        KeywordChangetable,
        KeywordCharset,
        KeywordCheckpoint,
        KeywordClone,
        KeywordClustered,
        KeywordCollate,
        KeywordColumns,
        KeywordColumnstore,
        KeywordComment,
        KeywordCommit,
        KeywordCommand,
        KeywordCompression,
        KeywordCompute,
        KeywordConcurrent,
        KeywordConcurrently,
        KeywordConnect,
        KeywordConnectBy,
        KeywordConnectByRoot,
        KeywordConflict,
        KeywordConsistent,
        KeywordConstraint,
        KeywordConstraints,
        KeywordContract,
        KeywordConversation,
        KeywordCopy,
        KeywordCredential,
        KeywordCryptographic,
        KeywordCube,
        KeywordCurrentSchema,
        KeywordCursor,
        KeywordCycle,
        KeywordData,
        KeywordDatefirst,
        KeywordDbcc,
        KeywordDeep,
        KeywordDefault,
        KeywordDeferrable,
        KeywordDeferred,
        KeywordDefiner,
        KeywordDelete,
        KeywordDenseRank,
        KeywordDeny,
        KeywordDepth,
        KeywordDesc,
        KeywordDescribe,
        KeywordDetach,
        KeywordDialog,
        KeywordDictionary,
        KeywordDisable,
        KeywordDistributeBy,
        KeywordDiv,
        KeywordDo,
        KeywordDuplicate,
        KeywordDynamic,
        KeywordEach,
        KeywordEnable,
        KeywordEnclosed,
        KeywordEnd,
        KeywordEndpoint,
        KeywordEnforced,
        KeywordEngine,
        KeywordEnum,
        KeywordEscape,
        KeywordEscaped,
        KeywordEvent,
        KeywordEvery,
        KeywordExclude,
        KeywordExcluding,
        KeywordExclusive,
        KeywordExecute,
        KeywordExport,
        KeywordFail,
        KeywordFalse,
        KeywordFields,
        KeywordFile,
        KeywordFilestream,
        KeywordFilter,
        KeywordFinal,
        KeywordFirst,
        KeywordFlashback,
        KeywordForce,
        KeywordForeign,
        KeywordFormat,
        KeywordForward,
        KeywordFull,
        KeywordFulltext,
        KeywordGenerated,
        KeywordGet,
        KeywordGlobal,
        KeywordGroupingSets,
        KeywordGroupOf,
        KeywordGroups,
        KeywordHash,
        KeywordHybrid,
        KeywordIdentified,
        KeywordIdentityInsert,
        KeywordImmediate,
        KeywordInclude,
        KeywordIncluding,
        KeywordIncrement,
        KeywordInfile,
        KeywordInherit,
        KeywordInherits,
        KeywordInitially,
        KeywordInout,
        KeywordInstead,
        KeywordInterval,
        KeywordInvisible,
        KeywordIsnull,
        KeywordAbsent,
        KeywordJsonArray,
        KeywordJsonArrayagg,
        KeywordJsonExists,
        KeywordJsonObject,
        KeywordJsonObjectagg,
        KeywordJsonQuery,
        KeywordJsonTable,
        KeywordJsonValue,
        KeywordLax,
        KeywordWrapper,
        KeywordKeep,
        KeywordKey,
        KeywordKill,
        KeywordLast,
        KeywordLeft,
        KeywordLevel,
        KeywordLimit,
        KeywordLinear,
        KeywordLink,
        KeywordListen,
        KeywordLoad,
        KeywordLocal,
        KeywordLocation,
        KeywordLock,
        KeywordLockTimeout,
        KeywordLog,
        KeywordLogin,
        KeywordLowPriority,
        KeywordMasked,
        KeywordMaster,
        KeywordMatch,
        KeywordMatchRecognize,
        KeywordMatched,
        KeywordMaxvalue,
        KeywordMember,
        KeywordMerge,
        KeywordMessage,
        KeywordMinvalue,
        KeywordMode,
        KeywordModify,
        KeywordNatural,
        KeywordNested,
        KeywordNext,
        KeywordNo,
        KeywordNocache,
        KeywordNocheck,
        KeywordNocount,
        KeywordNocycle,
        KeywordNonclustered,
        KeywordNothing,
        KeywordNotify,
        KeywordNotnull,
        KeywordNowait,
        KeywordNulls,
        KeywordOf,
        KeywordOffset,
        KeywordOn,
        KeywordOnline,
        KeywordOnly,
        KeywordOpen,
        KeywordOpenrowset,
        KeywordOperator,
        KeywordOption,
        KeywordOptionally,
        KeywordOptions,
        KeywordOrdinality,
        KeywordOthers,
        KeywordOutput,
        KeywordOver,
        KeywordOverlaps,
        KeywordOverriding,
        KeywordOverwrite,
        KeywordOwned,
        KeywordParallel,
        KeywordParse,
        KeywordPartition,
        KeywordPartitions,
        KeywordPath,
        KeywordPercent,
        KeywordPeriod,
        KeywordPersisted,
        KeywordPivot,
        KeywordPlacing,
        KeywordPlan,
        KeywordPolicy,
        KeywordPragma,
        KeywordPredict,
        KeywordPreserve,
        KeywordPrint,
        KeywordPrior,
        KeywordPrivileges,
        KeywordProgram,
        KeywordPublic,
        KeywordPurge,
        KeywordPut,
        KeywordQuery,
        KeywordQueue,
        KeywordQuotedIdentifier,
        KeywordRaiserror,
        KeywordRange,
        KeywordRebuild,
        KeywordReceive,
        KeywordReconfigure,
        KeywordRecursive,
        KeywordReferences,
        KeywordRefresh,
        KeywordReindex,
        KeywordRls,
        KeywordUnload,
        KeywordDatashare,
        KeywordDeallocate,
      KeywordLibrary,
      KeywordMasking,
      KeywordModel,
      KeywordPrepare,
        KeywordRelative,
        KeywordRelease,
        KeywordRename,
        KeywordReplace,
        KeywordReplication,
        KeywordResource,
        KeywordRestart,
        KeywordRestore,
        KeywordReturns,
        KeywordReverse,
        KeywordRight,
        KeywordRole,
        KeywordRollup,
        KeywordRoute,
        KeywordRow,
        KeywordRowFormat,
        KeywordRowguidcol,
        KeywordRowid,
        KeywordRows,
        KeywordRule,
        KeywordSavepoint,
        KeywordSchedule,
        KeywordScoped,
        KeywordSearch,
        KeywordSecurity,
        KeywordSemi,
        KeywordSend,
        KeywordServer,
        KeywordService,
        KeywordSet,
        KeywordSettings,
        KeywordShallow,
        KeywordShare,
        KeywordShared,
        KeywordShow,
        KeywordSnapshot,
        KeywordSparse,
        KeywordSpatial,
        KeywordSqlCalcFoundRows,
        KeywordSqlSecurity,
        KeywordStart,
        KeywordStarting,
        KeywordStatement,
        KeywordStatistics,
        KeywordStorage,
        KeywordStored,
        KeywordStream,
        KeywordStreamlit,
        KeywordStrict,
        KeywordSwitch,
        KeywordSynonym,
        KeywordSystem,
        KeywordSystemTime,
        KeywordTablespace,
        KeywordTarget,
        KeywordTags,
        KeywordTblproperties,
        KeywordTemporary,
        KeywordTerminated,
        KeywordTextimageOn,
        KeywordThrow,
        KeywordTies,
        KeywordTo,
        KeywordTop,
        KeywordTransaction,
        KeywordTransfer,
        KeywordTrue,
        KeywordTruncate,
        KeywordTryParse,
        KeywordUnique,
        KeywordUnknown,
        KeywordUnnest,
        KeywordUnpivot,
        KeywordUpdate,
        KeywordUsage,
        KeywordUse,
        KeywordUser,
        KeywordValidate,
        KeywordValue,
        KeywordVar,
        KeywordVersions,
        KeywordVirtual,
        KeywordVisible,
        KeywordVolatile,
        KeywordWait,
        KeywordWaitfor,
        // ISO SQL PSM keywords: allowed as identifiers in expression context
        KeywordElseif,
        KeywordElsif,
        KeywordHandler,
        KeywordIterate,
        KeywordLeave,
        KeywordLoop,
        KeywordRepeat,
        KeywordUntil,
        KeywordWhile,
        KeywordWindow,
        KeywordWithinGroup,
        KeywordWithout,
        KeywordWork,
        KeywordWorkload,
        KeywordXactAbort,
        KeywordTimeZone,
        KeywordZone,
        KeywordAssert,
        KeywordUndrop,
        KeywordFiles,
        KeywordReservation,
        KeywordCapacity,
        KeywordRaise,
        KeywordException,
        KeywordError,
        KeywordExtend,
        KeywordPrewhere,
        KeywordTtl,
        KeywordCodec,
        KeywordEphemeral,
        KeywordAlias,
        KeywordTotals,
        KeywordFill,
        KeywordInterpolate,
        KeywordStep,
        KeywordStaleness,
        KeywordPopulate,
        KeywordLive,
        KeywordDeduplicate,
        KeywordProjection,
        KeywordGranularity,
        KeywordCluster,
        KeywordMutation,
        KeywordSync,
        KeywordAsync,
        KeywordClear,
        KeywordFreeze,
        KeywordUnfreeze,
        KeywordMaterialize,
        KeywordWatch,
        KeywordLayout,
        KeywordLifetime,
        KeywordAst,
        KeywordSyntax,
        KeywordPipeline,
        KeywordEstimate,
        KeywordDictionaries,
        KeywordProcesslist,
        KeywordStatus,
        KeywordVariables,
        KeywordDelta,
        KeywordZorder,
        KeywordVolume,
        KeywordVolumes,
        KeywordCatalogs,
        KeywordRetain,
        KeywordHours,
        KeywordDry,
        KeywordRun,
        KeywordLiquid,
        KeywordDetail,
        KeywordHistory,
        KeywordChanges,
        KeywordMask,
        KeywordWidget,
        KeywordIdentifier,
        KeywordUnset,
        KeywordLazy,
        KeywordRecover,
        KeywordVersion,
        KeywordBucket,
        KeywordJar,
        KeywordNoscan,
        KeywordCodegen,
        KeywordFormatOptions,
        KeywordCopyOptions,
        KeywordTask,
        KeywordTasks,
        KeywordPipe,
        KeywordPipes,
        KeywordStages,
        KeywordStreams,
        KeywordWarehouses,
        KeywordRoles,
        KeywordGrants,
        KeywordParameters,
        KeywordObjects,
        KeywordRemove,
        KeywordRm,
        KeywordLs,
        KeywordInformation,
        KeywordBlock,
        KeywordSeed,
        KeywordSuspend,
        KeywordResume,
        KeywordTerse,
        KeywordSecure,
        KeywordIntegration,
        KeywordSwap,
        KeywordStats,
        KeywordMeasures,
        KeywordPattern,
        KeywordDefine,
        KeywordGraphviz,
        KeywordLogical,
        KeywordDistributed,
        KeywordProperties,
      ].into_iter().collect();
      set |= *alterable_object_keywords;
      set |= *database_object_keywords;
      set |= *subquery_predicate_keywords;
      set |= *data_type_keywords;
      set |= *allowed_no_paren_function_tokens;
      set.remove(KeywordUnion);
      set
    },
    /* Statement boundaries */
    pub statement_end_tokens: SyntaxKindSet =
      enumset::enum_set!(Eof | Semicolon | CustomStatementDelimiter | CustomBatchDelimiter),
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
      // ISO SQL F661: TABLE t (shorthand for SELECT * FROM t)
      (&[KeywordTable],    SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[KeywordFrom],     SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      (&[LParen],          SyntaxDispatchEntry::handler(1, D::parse_dml_query_statement)),
      // DCL
      (&[KeywordGrant],    SyntaxDispatchEntry::handler(1, D::parse_grant)),
      (&[KeywordRevoke],   SyntaxDispatchEntry::handler(1, D::parse_revoke)),
      // TCL
      // ISO SQL T151: BEGIN ATOMIC...END compound statement (rank 2 beats plain BEGIN rank 1)
      (&[KeywordBegin, KeywordAtomic], SyntaxDispatchEntry::handler(2, D::parse_compound_statement)),
      (&[KeywordBegin],    SyntaxDispatchEntry::handler(1, D::parse_begin)),
      (&[KeywordStart],    SyntaxDispatchEntry::handler(1, D::parse_begin)),
      (&[KeywordCommit],   SyntaxDispatchEntry::handler(1, D::parse_commit)),
      (&[KeywordRollback], SyntaxDispatchEntry::handler(1, D::parse_rollback)),
      // EXPLAIN
      (&[KeywordExplain],  SyntaxDispatchEntry::handler(1, D::parse_explain)),
      // ISO diagnostics
      (&[KeywordGet, KeywordDiagnostics],          SyntaxDispatchEntry::handler(1, D::parse_get_diagnostics_statement)),
      (&[KeywordGet],                              SyntaxDispatchEntry::handler(1, D::parse_get_diagnostics_statement)),
      // ISO SQL routine control
      (&[KeywordReturn],     SyntaxDispatchEntry::handler(1, D::parse_return_statement)),
      // ISO SQL condition handling (SIGNAL/RESIGNAL)
      (&[KeywordSignal],     SyntaxDispatchEntry::handler(1, D::parse_signal_statement)),
      (&[KeywordResignal],   SyntaxDispatchEntry::handler(1, D::parse_resignal_statement)),
      // ISO SQL PSM control-flow
      (&[KeywordIf],       SyntaxDispatchEntry::handler(1, D::parse_if_statement)),
      (&[KeywordWhile],    SyntaxDispatchEntry::handler(1, D::parse_while_statement)),
      (&[KeywordLoop],     SyntaxDispatchEntry::handler(1, D::parse_loop_statement)),
      (&[KeywordRepeat],   SyntaxDispatchEntry::handler(1, D::parse_repeat_statement)),
      (&[KeywordFor],      SyntaxDispatchEntry::handler(1, D::parse_for_statement)),
      (&[KeywordIterate],  SyntaxDispatchEntry::handler(1, D::parse_iterate_statement)),
      (&[KeywordLeave],    SyntaxDispatchEntry::handler(1, D::parse_leave_statement)),
      (&[KeywordCase],     SyntaxDispatchEntry::handler(1, D::parse_case_statement)),
      // ISO dynamic SQL
      (&[KeywordPrepare],    SyntaxDispatchEntry::handler(1, D::parse_prepare_statement)),
      (&[KeywordDeallocate], SyntaxDispatchEntry::handler(1, D::parse_deallocate_statement)),
      // ISO SQL F731: connection management
      (&[KeywordConnect],    SyntaxDispatchEntry::handler(1, D::parse_connect_statement)),
      (&[KeywordDisconnect], SyntaxDispatchEntry::handler(1, D::parse_disconnect_statement)),
      // Commands
      (&[KeywordCommand],  SyntaxDispatchEntry::handler(1, D::parse_expression_or_command_statement)),
      (&[KeywordExecute],  SyntaxDispatchEntry::handler(1, D::parse_execute_statement)),
      (&[KeywordFetch],    SyntaxDispatchEntry::handler(1, D::parse_fetch_statement)),
      (&[KeywordShow],     SyntaxDispatchEntry::handler(1, D::parse_show_statement)),
      (&[KeywordComment],  SyntaxDispatchEntry::handler(1, D::parse_comment_statement)),
      (&[KeywordDeclare],  SyntaxDispatchEntry::handler(1, D::parse_declare_statement)),
      (&[KeywordOpen],     SyntaxDispatchEntry::handler(1, D::parse_open_cursor_statement)),
      (&[KeywordClose],    SyntaxDispatchEntry::handler(1, D::parse_close_cursor_statement)),
      // Utility statements
      (&[KeywordSet],       SyntaxDispatchEntry::handler(1, D::parse_set_statement)),
      (&[KeywordUse],       SyntaxDispatchEntry::handler(1, D::parse_use_statement)),
      (&[KeywordDescribe],  SyntaxDispatchEntry::handler(1, D::parse_describe_statement)),
      (&[KeywordDesc],      SyntaxDispatchEntry::handler(1, D::parse_describe_statement)),
      (&[KeywordCall],      SyntaxDispatchEntry::handler(1, D::parse_call_statement)),
      (&[KeywordSavepoint], SyntaxDispatchEntry::handler(1, D::parse_savepoint_statement)),
      (&[KeywordRelease],   SyntaxDispatchEntry::handler(1, D::parse_release_savepoint_statement)),
      (&[KeywordCopy],      SyntaxDispatchEntry::handler(1, D::parse_copy_statement)),
      (&[KeywordLock],      SyntaxDispatchEntry::handler(1, D::parse_lock_statement)),
      (&[KeywordAnalyze],   SyntaxDispatchEntry::handler(1, D::parse_analyze_statement)),
      (&[KeywordVacuum],    SyntaxDispatchEntry::handler(1, D::parse_vacuum_statement)),
      (&[KeywordRefresh],   SyntaxDispatchEntry::handler(1, D::parse_refresh_statement)),
      (&[KeywordPragma],    SyntaxDispatchEntry::handler(1, D::parse_pragma_statement)),
      (&[KeywordAttach],    SyntaxDispatchEntry::handler(1, D::parse_attach_statement)),
      (&[KeywordDetach],    SyntaxDispatchEntry::handler(1, D::parse_detach_statement)),
      (&[KeywordKill],      SyntaxDispatchEntry::handler(1, D::parse_kill_statement)),
      (&[KeywordCache],     SyntaxDispatchEntry::handler(1, D::parse_cache_statement)),
      (&[KeywordUncache],   SyntaxDispatchEntry::handler(1, D::parse_uncache_statement)),
      (&[KeywordLoad],      SyntaxDispatchEntry::handler(1, D::parse_load_statement)),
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
      (&[KeywordAssertion],                 SyntaxDispatchEntry::handler(1, D::parse_create_assertion)),
      (&[KeywordCharacterSet],              SyntaxDispatchEntry::handler(1, D::parse_create_character_set)),
      (&[KeywordChar],                      SyntaxDispatchEntry::handler(1, D::parse_create_character_set)),
      (&[KeywordCollation],                 SyntaxDispatchEntry::handler(1, D::parse_create_collation)),
      (&[KeywordDatabase],                  SyntaxDispatchEntry::handler(1, D::parse_create_database)),
      (&[KeywordFunction],                  SyntaxDispatchEntry::handler(1, D::parse_create_function)),
      (&[KeywordTable, KeywordFunction],    SyntaxDispatchEntry::handler(1, D::parse_create_function)),
      (&[KeywordIndex],                     SyntaxDispatchEntry::handler(1, D::parse_create_index)),
      (&[KeywordPackage],                   SyntaxDispatchEntry::handler(1, D::parse_create_package)),
      (&[KeywordProcedure],                 SyntaxDispatchEntry::handler(1, D::parse_create_procedure)),
      (&[KeywordDomain],                    SyntaxDispatchEntry::handler(1, D::parse_create_domain)),
      (&[KeywordSchema],                    SyntaxDispatchEntry::handler(1, D::parse_create_schema)),
      (&[KeywordSequence],                  SyntaxDispatchEntry::handler(1, D::parse_create_sequence)),
      (&[KeywordTable],                     SyntaxDispatchEntry::handler(1, D::parse_create_table)),
      (&[KeywordTrigger],                   SyntaxDispatchEntry::handler(1, D::parse_create_trigger)),
      (&[KeywordConstraint, KeywordTrigger], SyntaxDispatchEntry::handler(1, D::parse_create_trigger)),
      (&[KeywordType],                      SyntaxDispatchEntry::handler(1, D::parse_create_type)),
      (&[KeywordView],                      SyntaxDispatchEntry::handler(1, D::parse_create_view)),
      (&[KeywordUser],                      SyntaxDispatchEntry::handler(1, |context| context.parse_create_user::<D>())),
      (&[KeywordRole],                      SyntaxDispatchEntry::handler(1, |context| context.parse_create_role::<D>())),
      (&[KeywordCast],                      SyntaxDispatchEntry::handler(1, D::parse_create_cast)),
      (&[KeywordOrdering],                  SyntaxDispatchEntry::handler(1, D::parse_create_ordering)),
      (&[KeywordTranslation],               SyntaxDispatchEntry::handler(1, D::parse_create_translation)),
      (&[KeywordTransform],                 SyntaxDispatchEntry::handler(1, D::parse_create_transform)),
      (&[KeywordProperty, KeywordGraph],    SyntaxDispatchEntry::handler(1, D::parse_create_property_graph)),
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
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties, e.g `OF type_name`, `PARTITION OF parent`, BigQuery `OPTIONS(...)`, Trino `WITH(...)`, `PARTITION BY`, `CLUSTER BY`
    pub create_table_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOf],                   SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_of::<D>())),
      (&[KeywordPartition, KeywordOf], SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_partition_of::<D>())),
      (&[KeywordOptions],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: OptionsProperty, prefix: &[KeywordOptions], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordWith, LParen],         SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: WithProperty, prefix: &[KeywordWith], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordPartitionBy],          SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordPartitionedBy],     SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordPartitionedByUnderscore], SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionedByUnderscore], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordClusterBy],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: ClusterByProperty, prefix: &[KeywordClusterBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordComment],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
    ]),

    // Post-schema properties, e.g `ENGINE=InnoDB`, `WITH(...)`, `OPTIONS(...)`, `INHERITS(...)`, `PARTITION BY`
    pub create_table_post_schema_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordEngine],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: EngineProperty, prefix: &[KeywordEngine], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordDefault, KeywordCharacterSet], SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordDefault, KeywordCharacterSet], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordDefault, KeywordCharset],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordDefault, KeywordCharset], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordCharacterSet],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordCharacterSet], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordCharset],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordCharset], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordDefault, KeywordCollate],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CollateProperty, prefix: &[KeywordDefault, KeywordCollate], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordCollate],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CollateProperty, prefix: &[KeywordCollate], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordAutoIncrement],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: AutoIncrementProperty, prefix: &[KeywordAutoIncrement], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordAutoincrement],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: AutoIncrementProperty, prefix: &[KeywordAutoincrement], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordComment],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordRowFormat],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: RowFormatProperty, prefix: &[KeywordRowFormat], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordRowFormatUnderscore],          SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: RowFormatProperty, prefix: &[KeywordRowFormatUnderscore], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordTablespace],                   SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: TablespaceProperty, prefix: &[KeywordTablespace], eq: PropertyEqMode::None, value: PropertyValueKind::Identifier }))),
      (&[KeywordPartitionBy],                  SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordPartitionedBy],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordPartitionedByUnderscore],    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionedByUnderscore], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordClusterBy],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: ClusterByProperty, prefix: &[KeywordClusterBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordDistributedBy],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: DistributedByProperty, prefix: &[KeywordDistributedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordSortBy],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: SortByProperty, prefix: &[KeywordSortBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordSortedBy],                   SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: SortByProperty, prefix: &[KeywordSortedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordOrderBy],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: SortByProperty, prefix: &[KeywordOrderBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordStored, KeywordAs],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: StoredAsProperty, prefix: &[KeywordStored, KeywordAs], eq: PropertyEqMode::None, value: PropertyValueKind::Identifier }))),
      (&[KeywordLocation],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: LocationProperty, prefix: &[KeywordLocation], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordTblproperties],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: TablePropertiesProperty, prefix: &[KeywordTblproperties], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordWith, LParen],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: WithProperty, prefix: &[KeywordWith], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordOptions],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: OptionsProperty, prefix: &[KeywordOptions], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordOn, KeywordCommit],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_on_commit_property::<D>())),
      (&[KeywordInherits],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_inherits_property::<D>())),
      (&[KeywordUsing],                        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: UsingProperty, prefix: &[KeywordUsing], eq: PropertyEqMode::None, value: PropertyValueKind::Identifier }))),
      (&[KeywordWithout, KeywordRowid],        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: WithoutRowidProperty, prefix: &[KeywordWithout, KeywordRowid], eq: PropertyEqMode::None, value: PropertyValueKind::None }))),
      (&[KeywordStrict],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: StrictProperty, prefix: &[KeywordStrict], eq: PropertyEqMode::None, value: PropertyValueKind::None }))),
      (&[KeywordFor, KeywordValues],           SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
      (&[KeywordDefault],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
      // ISO SQL T151: system-versioned temporal tables (must precede CTAS check to prevent WITH matching as CTE)
      (&[KeywordWith, KeywordSystem, KeywordVersioning], SyntaxDispatchEntry::handler(1, |context| context.parse_with_system_versioning_clause::<D>())),
    ]),

    // Optional handler replacing the default `parse_create_table_post_schema` logic entirely
    pub create_table_post_schema_handler: Option<fn(&mut ParserContext<'_>)> = None,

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
      (&[KeywordWith, KeywordData],            SyntaxDispatchEntry::handler(1, |context| context.parse_with_data_clause::<D>())),
      (&[KeywordWith, KeywordNo, KeywordData], SyntaxDispatchEntry::handler(1, |context| context.parse_with_data_clause::<D>())),
      (&[KeywordEngine],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: EngineProperty, prefix: &[KeywordEngine], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordDefault, KeywordCharacterSet], SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordDefault, KeywordCharacterSet], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordDefault, KeywordCharset],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordDefault, KeywordCharset], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordCharacterSet],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordCharacterSet], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordCharset],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CharacterSetProperty, prefix: &[KeywordCharset], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordDefault, KeywordCollate],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CollateProperty, prefix: &[KeywordDefault, KeywordCollate], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordCollate],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CollateProperty, prefix: &[KeywordCollate], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordAutoIncrement],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: AutoIncrementProperty, prefix: &[KeywordAutoIncrement], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordAutoincrement],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: AutoIncrementProperty, prefix: &[KeywordAutoincrement], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordComment],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordRowFormat],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: RowFormatProperty, prefix: &[KeywordRowFormat], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordRowFormatUnderscore],          SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: RowFormatProperty, prefix: &[KeywordRowFormatUnderscore], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordTablespace],                   SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: TablespaceProperty, prefix: &[KeywordTablespace], eq: PropertyEqMode::None, value: PropertyValueKind::Identifier }))),
      (&[KeywordPartitionBy],                  SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordPartitionedBy],              SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordPartitionedByUnderscore],    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: PartitionByProperty, prefix: &[KeywordPartitionedByUnderscore], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordClusterBy],                    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: ClusterByProperty, prefix: &[KeywordClusterBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordDistributedBy],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: DistributedByProperty, prefix: &[KeywordDistributedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordSortBy],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: SortByProperty, prefix: &[KeywordSortBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordSortedBy],                   SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: SortByProperty, prefix: &[KeywordSortedBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordOrderBy],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: SortByProperty, prefix: &[KeywordOrderBy], eq: PropertyEqMode::None, value: PropertyValueKind::ExpressionList }))),
      (&[KeywordStored, KeywordAs],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: StoredAsProperty, prefix: &[KeywordStored, KeywordAs], eq: PropertyEqMode::None, value: PropertyValueKind::Identifier }))),
      (&[KeywordLocation],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: LocationProperty, prefix: &[KeywordLocation], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordTblproperties],                SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: TablePropertiesProperty, prefix: &[KeywordTblproperties], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordWith, LParen],                 SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: WithProperty, prefix: &[KeywordWith], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordOptions],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: OptionsProperty, prefix: &[KeywordOptions], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordOn, KeywordCommit],            SyntaxDispatchEntry::handler(1, |context| context.parse_table_on_commit_property::<D>())),
      (&[KeywordInherits],                     SyntaxDispatchEntry::handler(1, |context| context.parse_table_inherits_property::<D>())),
      (&[KeywordUsing],                        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: UsingProperty, prefix: &[KeywordUsing], eq: PropertyEqMode::None, value: PropertyValueKind::Identifier }))),
      (&[KeywordWithout, KeywordRowid],        SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: WithoutRowidProperty, prefix: &[KeywordWithout, KeywordRowid], eq: PropertyEqMode::None, value: PropertyValueKind::None }))),
      (&[KeywordStrict],                       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: StrictProperty, prefix: &[KeywordStrict], eq: PropertyEqMode::None, value: PropertyValueKind::None }))),
      (&[KeywordFor, KeywordValues],           SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
      (&[KeywordDefault],                      SyntaxDispatchEntry::handler(1, |context| context.parse_table_partition_bound_property::<D>())),
      // ISO SQL T151: system-versioned temporal tables
      (&[KeywordWith, KeywordSystem, KeywordVersioning], SyntaxDispatchEntry::handler(1, |context| context.parse_with_system_versioning_clause::<D>())),
    ]),

    // Column-level constraints inside `CREATE TABLE (...)`
    pub column_constraints: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordNot, KeywordNull],                                                 SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: NotNullConstraint, prefix: &[KeywordNot, KeywordNull], value: ColumnConstraintValue::None, constraint_modifiers: Some(&D::parser_config().constraint_modifiers) }))),
      (&[KeywordNull],                                                             SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: NullConstraint, prefix: &[KeywordNull], value: ColumnConstraintValue::None, constraint_modifiers: Some(&D::parser_config().constraint_modifiers) }))),
      (&[KeywordPrimaryKey],                                                       SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_column_primary_key_constraint::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: Some(&config.constraint_modifiers),
        })
      })),
      (&[KeywordUnique],                                                           SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: UniqueConstraint, prefix: &[KeywordUnique], value: ColumnConstraintValue::None, constraint_modifiers: Some(&D::parser_config().constraint_modifiers) }))),
      (&[KeywordDefault],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: DefaultConstraint, prefix: &[KeywordDefault], value: ColumnConstraintValue::Expression, constraint_modifiers: None }))),
      (&[KeywordCheck],                                                            SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: CheckConstraint, prefix: &[KeywordCheck], value: ColumnConstraintValue::Expression, constraint_modifiers: Some(&D::parser_config().constraint_modifiers) }))),
      (&[KeywordReferences],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_references_constraint::<D>(&D::parser_config().constraint_modifiers))),
      (&[KeywordAutoIncrement],                                                    SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: AutoIncrementConstraint, prefix: &[KeywordAutoIncrement], value: ColumnConstraintValue::None, constraint_modifiers: None }))),
      (&[KeywordAutoincrement],                                                   SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: AutoIncrementConstraint, prefix: &[KeywordAutoincrement], value: ColumnConstraintValue::None, constraint_modifiers: None }))),
      (&[KeywordIdentity],                                                         SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordAs, KeywordIdentity],                            SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordAlways, KeywordAs, KeywordIdentity],             SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordBy, KeywordDefault, KeywordAs, KeywordIdentity], SyntaxDispatchEntry::handler(1, |context| context.parse_column_identity_constraint::<D>())),
      (&[KeywordGenerated, KeywordAs, KeywordRow],                                 SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_event_constraint::<D>())),
      (&[KeywordGenerated, KeywordAlways, KeywordAs, KeywordRow],                  SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_event_constraint::<D>())),
      (&[KeywordGenerated, KeywordAs],                                             SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordGenerated, KeywordAlways, KeywordAs],                              SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordGenerated, KeywordBy, KeywordDefault, KeywordAs],                  SyntaxDispatchEntry::handler(1, |context| context.parse_column_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordCollate],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: CollateConstraint, prefix: &[KeywordCollate], value: ColumnConstraintValue::Identifier, constraint_modifiers: None }))),
      (&[KeywordComment],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: CommentConstraint, prefix: &[KeywordComment], value: ColumnConstraintValue::Expression, constraint_modifiers: None }))),
      (&[KeywordCharacterSet],                                                     SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: CharacterSetConstraint, prefix: &[KeywordCharacterSet], value: ColumnConstraintValue::Identifier, constraint_modifiers: None }))),
      (&[KeywordOn, KeywordUpdate],                                                SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: OnUpdateConstraint, prefix: &[KeywordOn, KeywordUpdate], value: ColumnConstraintValue::Expression, constraint_modifiers: None }))),
      (&[KeywordVisible],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: VisibilityConstraint, prefix: &[KeywordVisible], value: ColumnConstraintValue::None, constraint_modifiers: None }))),
      (&[KeywordInvisible],                                                        SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: VisibilityConstraint, prefix: &[KeywordInvisible], value: ColumnConstraintValue::None, constraint_modifiers: None }))),
      (&[KeywordOptions],                                                          SyntaxDispatchEntry::handler(1, |context| context.parse_simple_column_constraint::<D>(&ColumnConstraintConfig { node_kind: OptionsProperty, prefix: &[KeywordOptions], value: ColumnConstraintValue::Expression, constraint_modifiers: None }))),
      (&[KeywordAs, LParen],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_as_generated_constraint::<D>(&ColumnGeneratedConstraintConfig { storage_keywords: &[KeywordStored, KeywordVirtual] }))),
      (&[KeywordConstraint],                                                       SyntaxDispatchEntry::handler(1, |context| context.parse_column_named_constraint::<D>(&D::parser_config().column_constraints))),
    ]),

    // Trailing constraint modifiers, e.g `[NOT] DEFERRABLE`, `INITIALLY DEFERRED|IMMEDIATE`, `[NOT] ENFORCED`, `NO INHERIT`, `ON CONFLICT <action>`
    pub constraint_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordDeferrable],                  SyntaxDispatchEntry::handler(1, |context| context.parse_deferability_clause::<D>())),
      (&[KeywordNot, KeywordDeferrable],      SyntaxDispatchEntry::handler(1, |context| context.parse_deferability_clause::<D>())),
      (&[KeywordInitially, KeywordDeferred],  SyntaxDispatchEntry::handler(1, |context| context.parse_initially_clause::<D>())),
      (&[KeywordInitially, KeywordImmediate], SyntaxDispatchEntry::handler(1, |context| context.parse_initially_clause::<D>())),
      (&[KeywordEnforced],                    SyntaxDispatchEntry::handler(1, |context| context.parse_enforced_clause::<D>())),
      (&[KeywordNot, KeywordEnforced],        SyntaxDispatchEntry::handler(1, |context| context.parse_enforced_clause::<D>())),
      (&[KeywordNo, KeywordInherit],          SyntaxDispatchEntry::handler(1, |context| context.parse_no_inherit_clause::<D>())),
      (&[KeywordOn, KeywordConflict],         SyntaxDispatchEntry::handler(1, |context| context.parse_constraint_on_conflict_modifier::<D>())),
    ]),

    /* COPY */

    // Post-target clauses for COPY, e.g `WITH (FORMAT csv)`, `FILE_FORMAT = (...)`
    pub copy_post_target_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    /* LOCK */

    // Post-name clauses for LOCK, e.g `IN ... MODE`, `NOWAIT`
    pub lock_post_name_clauses: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIn],     SyntaxDispatchEntry::handler(10, |context| context.parse_lock_mode_clause::<D>())),
      (&[KeywordNowait], SyntaxDispatchEntry::keyword(20)),
    ]),

    /* ANALYZE / VACUUM / PRAGMA */

    // Options for ANALYZE, e.g table reference, VERBOSE
    pub analyze_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Options for VACUUM, e.g table reference, FULL, VERBOSE
    pub vacuum_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Options for PRAGMA, e.g name = value
    pub pragma_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    /* ALTER TABLE */

    // Actions inside ALTER TABLE, e.g `ADD [COLUMN]`, `DROP [COLUMN]`, `RENAME TO`, `ALTER COLUMN`
    pub alter_table_actions: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordAdd, KeywordColumn],                              SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_add_column::<D>())),
      (&[KeywordAdd, KeywordConstraint],                            SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_add_constraint::<D>(&D::parser_config().table_constraints))),
      (&[KeywordAdd, KeywordPrimaryKey],                            SyntaxDispatchEntry::handler(11, |context| context.parse_alter_table_add_unnamed_constraint::<D>(&D::parser_config().table_constraints))),
      (&[KeywordAdd, KeywordUnique],                                SyntaxDispatchEntry::handler(11, |context| context.parse_alter_table_add_unnamed_constraint::<D>(&D::parser_config().table_constraints))),
      (&[KeywordAdd, KeywordForeignKey],                            SyntaxDispatchEntry::handler(11, |context| context.parse_alter_table_add_unnamed_constraint::<D>(&D::parser_config().table_constraints))),
      (&[KeywordAdd, KeywordCheck],                                 SyntaxDispatchEntry::handler(11, |context| context.parse_alter_table_add_unnamed_constraint::<D>(&D::parser_config().table_constraints))),
      // ISO SQL T151: ADD PERIOD FOR SYSTEM_TIME (begin_col, end_col)
      (&[KeywordAdd, KeywordPeriod, KeywordFor],                    SyntaxDispatchEntry::handler(11, |context| context.parse_alter_table_add_period::<D>())),
      (&[KeywordAdd],                                               SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_add_column::<D>())),
      (&[KeywordDrop, KeywordColumn],      SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_drop_column::<D>())),
      (&[KeywordDrop, KeywordConstraint],  SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_drop_constraint::<D>())),
      (&[KeywordDrop],                     SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_drop_column::<D>())),
      (&[KeywordAlter, KeywordColumn],     SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_alter_column::<D>())),
      (&[KeywordAlter],                    SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_alter_column::<D>())),
      (&[KeywordModify, KeywordColumn],    SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_alter_column::<D>())),
      (&[KeywordModify],                   SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_alter_column::<D>())),
      (&[KeywordRename, KeywordTo],         SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_rename::<D>())),
      (&[KeywordRename, KeywordAs],         SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_rename::<D>())),
      (&[KeywordRename, KeywordColumn],     SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_rename_column::<D>())),
      (&[KeywordRename, KeywordConstraint], SyntaxDispatchEntry::handler(11, |context| context.parse_alter_table_rename_constraint::<D>())),
      (&[KeywordRename],                    SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_rename::<D>())),
      (&[KeywordValidate, KeywordConstraint], SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_validate_constraint::<D>())),
      (&[KeywordValidate],                  SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_validate_constraint::<D>())),
      (&[KeywordSet, KeywordSchema],       SyntaxDispatchEntry::handler(11, |context| context.parse_alter_set_schema::<D>())),
      (&[KeywordSet, KeywordTablespace],   SyntaxDispatchEntry::handler(11, |context| context.parse_alter_set_tablespace::<D>())),
      (&[KeywordSet],                      SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_set::<D>(&D::parser_config().alter_table_set_options))),
      (&[KeywordOwner, KeywordTo],         SyntaxDispatchEntry::handler(11, |context| context.parse_alter_owner_to::<D>())),
    ]),

    // ALTER COLUMN actions, e.g `SET DEFAULT expr`, `DROP DEFAULT`, `TYPE type`
    pub alter_column_actions: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordSet, KeywordDefault],    SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_set_default::<D>())),
      (&[KeywordDrop, KeywordDefault],   SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_drop_default::<D>())),
      (&[KeywordSet, KeywordNot, KeywordNull], SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_set_not_null::<D>())),
      (&[KeywordDrop, KeywordNot, KeywordNull], SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_drop_not_null::<D>())),
      (&[KeywordSet, KeywordData, KeywordType], SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_type::<D>())),
      (&[KeywordType],                   SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_type::<D>())),
      (&[KeywordSet, KeywordGenerated],  SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_set_generated::<D>())),
      (&[KeywordDrop, KeywordIdentity],  SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_drop_identity::<D>())),
      (&[KeywordDrop, KeywordExpression], SyntaxDispatchEntry::handler(10, |context| context.parse_alter_column_drop_expression::<D>())),
    ]),

    // Optional handler replacing the default `parse_alter_column_action` logic entirely
    pub alter_column_action_handler: Option<fn(&mut ParserContext<'_>)> = None,

    // Non-parenthesized SET forms for ALTER TABLE, e.g `SET SCHEMA name`, `SET TABLESPACE name`
    pub alter_table_set_options: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordSchema],     SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_set_ident::<D>())),
      (&[KeywordTablespace], SyntaxDispatchEntry::handler(10, |context| context.parse_alter_table_set_ident::<D>())),
    ]),

    /* CREATE VIEW */

    // Prefix modifiers before VIEW, e.g `OR REPLACE`, `TEMP`, `TEMPORARY`
    pub create_view_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordTemp],               SyntaxDispatchEntry::keyword(2)),
      (&[KeywordTemporary],          SyntaxDispatchEntry::keyword(2)),
      (&[KeywordMaterialized],       SyntaxDispatchEntry::keyword(2)),
    ]),

    // Postfix modifiers after VIEW, e.g `IF NOT EXISTS`
    pub create_view_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name / pre-AS properties for VIEW, e.g `WITH (...)`, `OPTIONS (...)`, `COMMENT '...'`, `TBLPROPERTIES (...)`
    pub create_view_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWith],          SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_parenthesized_options::<D>())),
      (&[KeywordOptions],       SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_parenthesized_options::<D>())),
      (&[KeywordTblproperties], SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_parenthesized_options::<D>())),
      (&[KeywordComment],       SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
    ]),

    // Post-body properties after the query, e.g `WITH CHECK OPTION`, `WITH CASCADED CHECK OPTION`
    pub create_view_post_body_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWith, KeywordCascaded, KeywordCheck, KeywordOption], SyntaxDispatchEntry::handler(1, |context| context.parse_with_check_option_clause::<D>())),
      (&[KeywordWith, KeywordLocal, KeywordCheck, KeywordOption],    SyntaxDispatchEntry::handler(1, |context| context.parse_with_check_option_clause::<D>())),
      (&[KeywordWith, KeywordCheck, KeywordOption],                  SyntaxDispatchEntry::handler(1, |context| context.parse_with_check_option_clause::<D>())),
    ]),

    /* CREATE INDEX */

    // Prefix modifiers before INDEX, e.g `UNIQUE`, `FULLTEXT`, `SPATIAL`
    pub create_index_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordUnique],   SyntaxDispatchEntry::keyword(1)),
      (&[KeywordFulltext], SyntaxDispatchEntry::handler(1, |context| context.parse_index_type_modifier::<D>(1))),
      (&[KeywordSpatial],  SyntaxDispatchEntry::handler(1, |context| context.parse_index_type_modifier::<D>(1))),
    ]),

    // Postfix modifiers after INDEX, e.g `CONCURRENTLY`, `IF NOT EXISTS`
    pub create_index_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordConcurrently],                  SyntaxDispatchEntry::keyword(1)),
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(2, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name / pre-ON properties for CREATE INDEX, e.g MySQL `USING method`
    pub create_index_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordUsing], SyntaxDispatchEntry::handler(1, |context| context.parse_index_using_method::<D>())),
    ]),

    // Modifiers after ON in CREATE INDEX, e.g PostgreSQL `ONLY`
    pub create_index_post_on_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOnly], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Post-ON table / pre-column-list properties for CREATE INDEX, e.g PostgreSQL `USING method`
    pub create_index_post_on_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordUsing], SyntaxDispatchEntry::handler(1, |context| context.parse_index_using_method::<D>())),
    ]),

    // Post-body properties after the column list, e.g `WHERE`, `INCLUDE`, `USING`
    pub create_index_post_body_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWhere],   SyntaxDispatchEntry::handler(10, D::parse_where_clause)),
      (&[KeywordInclude], SyntaxDispatchEntry::handler(20, |context| context.parse_index_include_columns::<D>())),
      (&[KeywordUsing],   SyntaxDispatchEntry::handler(30, |context| context.parse_index_using_method::<D>())),
    ]),

    // Optional handler called after COLLATE in CREATE INDEX column spec (e.g. PostgreSQL opclass)
    pub create_index_post_column_handler: Option<fn(&mut ParserContext<'_>)> = None,

    /* CREATE SCHEMA */

    // Prefix modifiers before SCHEMA, e.g `OR REPLACE`, `TRANSIENT`
    pub create_schema_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordTransient],          SyntaxDispatchEntry::keyword(2)),
    ]),

    // Postfix modifiers after SCHEMA, e.g `IF NOT EXISTS`
    pub create_schema_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties for SCHEMA, e.g `OPTIONS (...)`, `WITH (...)`, `COMMENT`, `LOCATION`, `COLLATE`, `CLONE`
    pub create_schema_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOptions],  SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_parenthesized_options::<D>())),
      (&[KeywordWith],     SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_parenthesized_options::<D>())),
      (&[KeywordComment],  SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordLocation], SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: LocationProperty, prefix: &[KeywordLocation], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordCollate],  SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CollateProperty, prefix: &[KeywordCollate], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordClone],    SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_clone_target::<D>())),
    ]),

    /* CREATE DATABASE */

    // Prefix modifiers before DATABASE, e.g `OR REPLACE`, `TRANSIENT`
    pub create_database_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordTransient],          SyntaxDispatchEntry::keyword(2)),
    ]),

    // Postfix modifiers after DATABASE, e.g `IF NOT EXISTS`
    pub create_database_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties for DATABASE, e.g `ENCODING`, `COLLATE`, `COMMENT`, `LOCATION`, `OPTIONS`, `CLONE`
    pub create_database_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWith],     SyntaxDispatchEntry::keyword(1)),
      (&[KeywordEncoding], SyntaxDispatchEntry::handler(2, |context| context.parse_ddl_keyword_eq_expression::<D>())),
      (&[KeywordCollate],  SyntaxDispatchEntry::handler(2, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CollateProperty, prefix: &[KeywordCollate], eq: PropertyEqMode::Optional, value: PropertyValueKind::Identifier }))),
      (&[KeywordComment],  SyntaxDispatchEntry::handler(2, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
      (&[KeywordLocation], SyntaxDispatchEntry::handler(2, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: LocationProperty, prefix: &[KeywordLocation], eq: PropertyEqMode::None, value: PropertyValueKind::Expression }))),
      (&[KeywordOptions],  SyntaxDispatchEntry::handler(2, |context| context.parse_ddl_parenthesized_options::<D>())),
      (&[KeywordClone],    SyntaxDispatchEntry::handler(2, |context| context.parse_ddl_clone_target::<D>())),
    ]),

    /* CREATE SEQUENCE */

    // Prefix modifiers before SEQUENCE, e.g `OR REPLACE`, `TEMP`, `TEMPORARY`, `UNLOGGED`
    pub create_sequence_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace],       SyntaxDispatchEntry::keyword(1)),
      (&[KeywordGlobal, KeywordTemporary], SyntaxDispatchEntry::keyword(2)),
      (&[KeywordLocal, KeywordTemporary],  SyntaxDispatchEntry::keyword(2)),
      (&[KeywordTemporary],                SyntaxDispatchEntry::keyword(2)),
      (&[KeywordTemp],                     SyntaxDispatchEntry::keyword(2)),
      (&[KeywordUnlogged],                 SyntaxDispatchEntry::keyword(2)),
    ]),

    // Postfix modifiers after SEQUENCE, e.g `IF NOT EXISTS`
    pub create_sequence_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Sequence options, e.g `AS BIGINT`, `START WITH n`, `CACHE n`, `NO ...`
    pub create_sequence_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordAs],         SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_as_type::<D>())),
      (&[KeywordStartWith],  SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_start_with::<D>())),
      (&[KeywordIncrement],  SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_increment::<D>())),
      (&[KeywordMinvalue],   SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_minvalue::<D>())),
      (&[KeywordMaxvalue],   SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_maxvalue::<D>())),
      (&[KeywordCycle],      SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_cycle::<D>())),
      (&[KeywordOwned],      SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_owned_by::<D>())),
      (&[KeywordCache],      SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_cache::<D>())),
      (&[KeywordNo],         SyntaxDispatchEntry::handler(1, |context| context.parse_sequence_no_option::<D>())),
      (&[KeywordComment],    SyntaxDispatchEntry::handler(1, |context| context.parse_table_property::<D>(&TablePropertyConfig { node_kind: CommentProperty, prefix: &[KeywordComment], eq: PropertyEqMode::Optional, value: PropertyValueKind::Expression }))),
    ]),

    /* CREATE TYPE */

    // Prefix modifiers before TYPE, e.g `OR REPLACE`
    pub create_type_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Postfix modifiers after TYPE, e.g `IF NOT EXISTS`
    pub create_type_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // AS clause forms: ENUM, composite (parens), RANGE, etc
    pub create_type_as_forms: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordEnum],  SyntaxDispatchEntry::handler(1, |context| context.parse_type_enum::<D>())),
      (&[KeywordRange], SyntaxDispatchEntry::handler(1, |context| context.parse_type_range::<D>())),
      (&[LParen],       SyntaxDispatchEntry::handler(1, |context| context.parse_type_composite::<D>())),
    ]),

    // Post-body properties for CREATE TYPE
    pub create_type_post_body_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    /* CREATE TRIGGER */

    // Prefix modifiers before TRIGGER, e.g `OR REPLACE`, `CONSTRAINT`, `TEMP`, `TEMPORARY`
    pub create_trigger_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordConstraint],         SyntaxDispatchEntry::keyword(2)),
      (&[KeywordTemporary],          SyntaxDispatchEntry::keyword(2)),
      (&[KeywordTemp],               SyntaxDispatchEntry::keyword(2)),
    ]),

    // Postfix modifiers after TRIGGER, e.g `IF NOT EXISTS`
    pub create_trigger_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties for CREATE TRIGGER: timing and events
    pub create_trigger_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordBefore],              SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_timing::<D>())),
      (&[KeywordAfter],               SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_timing::<D>())),
      (&[KeywordInstead, KeywordOf],  SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_timing::<D>())),
      (&[KeywordInsert],              SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_event::<D>())),
      (&[KeywordUpdate],              SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_event::<D>())),
      (&[KeywordDelete],              SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_event::<D>())),
      (&[KeywordTruncate],            SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_event::<D>())),
    ]),

    /* DROP */

    // Object dispatch for `DROP <object> ...`
    pub drop_objects: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTable],                    SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordTable], node_kind: DropTableStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordTemporary, KeywordTable],  SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordTemporary, KeywordTable], node_kind: DropTableStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordTemp, KeywordTable],       SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordTemp, KeywordTable], node_kind: DropTableStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordView],                     SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordView], node_kind: DropViewStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordMaterialized, KeywordView], SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordMaterialized, KeywordView], node_kind: DropViewStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordIndex],                    SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordIndex], node_kind: DropIndexStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordAssertion],                SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordAssertion], node_kind: DropAssertionStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordDomain],                   SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordDomain], node_kind: DropDomainStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordCollation],                SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordCollation], node_kind: DropCollationStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordCharacterSet],             SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordCharacterSet], node_kind: DropCharacterSetStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordChar],                     SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordChar], node_kind: DropCharacterSetStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordSchema],                   SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordSchema], node_kind: DropSchemaStatement, target_kind: ObjectTargetKind::Schema }))),
      (&[KeywordDatabase],                 SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordDatabase], node_kind: DropDatabaseStatement, target_kind: ObjectTargetKind::Database }))),
      (&[KeywordFunction],                 SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordFunction], node_kind: DropFunctionStatement, target_kind: ObjectTargetKind::Function }))),
      (&[KeywordProcedure],                SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordProcedure], node_kind: DropProcedureStatement, target_kind: ObjectTargetKind::Function }))),
      (&[KeywordTrigger],                  SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordTrigger], node_kind: DropTriggerStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordType],                     SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordType], node_kind: DropTypeStatement, target_kind: ObjectTargetKind::Type }))),
      (&[KeywordSequence],                 SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordSequence], node_kind: DropSequenceStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordDictionary],               SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordDictionary], node_kind: DropDictionaryStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordFileFormat],               SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordFileFormat], node_kind: DropFileFormatStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordModel],                    SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordModel], node_kind: DropModelStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordUser],                     SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordUser], node_kind: DropUserStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordRole],                     SyntaxDispatchEntry::handler(1, |context| context.parse_drop_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordRole], node_kind: DropRoleStatement, target_kind: ObjectTargetKind::TableList }))),
      (&[KeywordCast],                     SyntaxDispatchEntry::handler(1, D::parse_drop_cast)),
      (&[KeywordOrdering],                 SyntaxDispatchEntry::handler(1, D::parse_drop_ordering)),
      (&[KeywordTranslation],              SyntaxDispatchEntry::handler(1, D::parse_drop_translation)),
      (&[KeywordTransform],                SyntaxDispatchEntry::handler(1, D::parse_drop_transform)),
      (&[KeywordProperty, KeywordGraph],   SyntaxDispatchEntry::handler(1, D::parse_drop_property_graph)),
    ]),

    // Postfix modifiers after the object keyword, e.g `IF EXISTS`
    pub drop_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_exists_clause::<D>())),
    ]),

    /* CREATE FUNCTION / PROCEDURE */

    // Prefix modifiers before FUNCTION/PROCEDURE, e.g `OR REPLACE`
    pub create_routine_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Postfix modifiers after FUNCTION/PROCEDURE, e.g `IF NOT EXISTS`
    pub create_routine_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-params properties for FUNCTION, e.g `RETURNS type`, `LANGUAGE lang`, `AS body`, `BEGIN ... END`
    pub create_function_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordReturns],  SyntaxDispatchEntry::handler(10, |context| context.parse_routine_returns::<D>())),
      (&[KeywordLanguage], SyntaxDispatchEntry::handler(20, |context| context.parse_routine_language::<D>())),
      (&[KeywordVolatile], SyntaxDispatchEntry::keyword(25)),
      (&[KeywordAs],       SyntaxDispatchEntry::handler(30, |context| context.parse_routine_as_body::<D>())),
      (&[KeywordBegin],    SyntaxDispatchEntry::handler(30, |context| context.parse_routine_begin_end_block::<D>())),
    ]),

    // Post-params properties for PROCEDURE, e.g `LANGUAGE lang`, `AS body`, `BEGIN ... END`
    pub create_procedure_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordLanguage], SyntaxDispatchEntry::handler(20, |context| context.parse_routine_language::<D>())),
      (&[KeywordVolatile], SyntaxDispatchEntry::keyword(25)),
      (&[KeywordAs],       SyntaxDispatchEntry::handler(30, |context| context.parse_routine_as_body::<D>())),
      (&[KeywordBegin],    SyntaxDispatchEntry::handler(30, |context| context.parse_routine_begin_end_block::<D>())),
    ]),

    /* CREATE PACKAGE */

    // Prefix modifiers before PACKAGE, e.g `OR REPLACE`
    pub create_package_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOr, KeywordReplace], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Postfix modifiers after PACKAGE, e.g `BODY`, `IF NOT EXISTS`
    pub create_package_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordBody],                          SyntaxDispatchEntry::keyword(1)),
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(2, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties before IS/AS in CREATE PACKAGE
    pub create_package_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Body items inside CREATE PACKAGE ... END
    pub create_package_items: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordProcedure], SyntaxDispatchEntry::handler(10, |context| context.parse_package_procedure_item::<D>())),
      (&[KeywordFunction],  SyntaxDispatchEntry::handler(10, |context| context.parse_package_function_item::<D>())),
    ]),

    /* GRANT / REVOKE */

    // Prefix modifiers after GRANT
    pub grant_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Prefix modifiers after REVOKE, e.g `GRANT OPTION FOR`
    pub revoke_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordGrant, KeywordOption, KeywordFor], SyntaxDispatchEntry::handler(1, |context| context.parse_grant_option_for_clause::<D>())),
    ]),

    // Object kinds after `ON` in GRANT/REVOKE
    pub grant_target_kinds: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTable],     SyntaxDispatchEntry::keyword(1)),
      (&[KeywordView],      SyntaxDispatchEntry::keyword(1)),
      (&[KeywordSequence],  SyntaxDispatchEntry::keyword(1)),
      (&[KeywordSchema],    SyntaxDispatchEntry::handler(1, |context| context.parse_grant_schema_target::<D>())),
      (&[KeywordDatabase],  SyntaxDispatchEntry::handler(1, |context| context.parse_grant_database_target::<D>())),
      (&[KeywordFunction],  SyntaxDispatchEntry::handler(1, |context| context.parse_grant_function_target::<D>())),
      (&[KeywordProcedure], SyntaxDispatchEntry::handler(1, |context| context.parse_grant_function_target::<D>())),
      (&[KeywordType],      SyntaxDispatchEntry::handler(1, |context| context.parse_grant_type_target::<D>())),
    ]),

    // Optional handler called after the grantee name (e.g. Redshift NAMESPACE 'id', Snowflake ROLE name)
    pub grant_grantee_suffix_handler: Option<fn(&mut ParserContext<'_>)> = None,

    // Post-grantee properties for GRANT, e.g `WITH GRANT OPTION`
    pub grant_post_grantee_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWith, KeywordGrant, KeywordOption], SyntaxDispatchEntry::handler(1, |context| context.parse_with_grant_option_clause::<D>())),
    ]),

    // Post-grantee properties for REVOKE, e.g `CASCADE`, `RESTRICT`
    pub revoke_post_grantee_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordCascade],  SyntaxDispatchEntry::handler(1, |context| context.parse_drop_behavior_clause::<D>())),
      (&[KeywordRestrict], SyntaxDispatchEntry::handler(1, |context| context.parse_drop_behavior_clause::<D>())),
    ]),

    /* DROP */

    // Post-name properties for DROP, e.g `ON table`, `CASCADE`, `RESTRICT`
    pub drop_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOn],       SyntaxDispatchEntry::handler(0, |context| context.parse_drop_on_table::<D>())),
      (&[KeywordCascade],  SyntaxDispatchEntry::handler(1, |context| context.parse_drop_behavior_clause::<D>())),
      (&[KeywordRestrict], SyntaxDispatchEntry::handler(1, |context| context.parse_drop_behavior_clause::<D>())),
    ]),

    /* CREATE USER */

    // Prefix modifiers before USER
    pub create_user_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Postfix modifiers after USER, e.g `IF NOT EXISTS`
    pub create_user_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties for CREATE USER
    pub create_user_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIdentified, KeywordBy], SyntaxDispatchEntry::handler(1, |context| {
        context.builder.start_node();
        context.eat_next_significant_token::<D>(); // IDENTIFIED
        context.eat_next_significant_token::<D>(); // BY
        D::parse_expression(context);
        context.builder.finish_node(AlterUserIdentifiedByClause);
      })),
    ]),

    /* CREATE ROLE */

    // Prefix modifiers before ROLE
    pub create_role_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Postfix modifiers after ROLE, e.g `IF NOT EXISTS`
    pub create_role_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordNot, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_not_exists_clause::<D>())),
    ]),

    // Post-name properties for CREATE ROLE
    pub create_role_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    /* ALTER USER */

    // Postfix modifiers after ALTER USER, e.g `IF EXISTS`
    pub alter_user_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Post-name properties for ALTER USER
    pub alter_user_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRename, KeywordTo], SyntaxDispatchEntry::handler(1, |context| {
        context.builder.start_node();
        context.eat_next_significant_token::<D>(); // RENAME
        context.eat_next_significant_token::<D>(); // TO
        D::parse_name_reference(context);
        context.builder.finish_node(AlterUserRenameClause);
      })),
      (&[KeywordIdentified, KeywordBy], SyntaxDispatchEntry::handler(1, |context| {
        context.builder.start_node();
        context.eat_next_significant_token::<D>(); // IDENTIFIED
        context.eat_next_significant_token::<D>(); // BY
        D::parse_expression(context);
        context.builder.finish_node(AlterUserIdentifiedByClause);
      })),
    ]),

    /* ALTER ROLE */

    // Postfix modifiers after ALTER ROLE, e.g `IF EXISTS`
    pub alter_role_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Post-name properties for ALTER ROLE
    pub alter_role_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRename, KeywordTo], SyntaxDispatchEntry::handler(1, |context| {
        context.builder.start_node();
        context.eat_next_significant_token::<D>(); // RENAME
        context.eat_next_significant_token::<D>(); // TO
        D::parse_name_reference(context);
        context.builder.finish_node(AlterRoleRenameClause);
      })),
    ]),

    /* ALTER */

    // Object dispatch for `ALTER <object> ...`
    pub alter_objects: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTable],                     SyntaxDispatchEntry::handler(1, |context| context.parse_alter_table::<D>())),
      (&[KeywordView],                      SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordView], node_kind: AlterViewStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordMaterialized, KeywordView], SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordMaterialized, KeywordView], node_kind: AlterViewStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordIndex],                     SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordIndex], node_kind: AlterIndexStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordSchema],                    SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordSchema], node_kind: AlterSchemaStatement, target_kind: ObjectTargetKind::Schema }))),
      (&[KeywordDatabase],                  SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordDatabase], node_kind: AlterDatabaseStatement, target_kind: ObjectTargetKind::Database }))),
      (&[KeywordFunction],                  SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordFunction], node_kind: AlterFunctionStatement, target_kind: ObjectTargetKind::Function }))),
      (&[KeywordProcedure],                 SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordProcedure], node_kind: AlterProcedureStatement, target_kind: ObjectTargetKind::Function }))),
      (&[KeywordTrigger],                   SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordTrigger], node_kind: AlterTriggerStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordSequence],                  SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence::<D>(&D::parser_config().alter_sequence_actions))),
      (&[KeywordType],                      SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordType], node_kind: AlterTypeStatement, target_kind: ObjectTargetKind::Type }))),
      (&[KeywordDictionary],                SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordDictionary], node_kind: AlterDictionaryStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordFile, KeywordFormat],       SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordFile, KeywordFormat], node_kind: AlterFileFormatStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordModel],                     SyntaxDispatchEntry::handler(1, |context| context.parse_alter_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordModel], node_kind: AlterModelStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordUser],                      SyntaxDispatchEntry::handler(1, |context| D::parse_alter_user(context))),
      (&[KeywordRole],                      SyntaxDispatchEntry::handler(1, |context| D::parse_alter_role(context))),
      (&[KeywordDomain],                    SyntaxDispatchEntry::handler(1, |context| context.parse_alter_domain::<D>(&D::parser_config().alter_domain_actions))),
      (&[KeywordProperty, KeywordGraph],    SyntaxDispatchEntry::handler(1, D::parse_alter_property_graph)),
    ]),

    // Postfix modifiers after `ALTER TABLE`, e.g `IF EXISTS`, `ONLY`
    pub alter_table_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_exists_clause::<D>())),
      (&[KeywordOnly],              SyntaxDispatchEntry::keyword(2)),
    ]),

    // Postfix modifiers after non-TABLE `ALTER <object>`, e.g `IF EXISTS`
    pub alter_object_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_exists_clause::<D>())),
    ]),

    // Actions for non-TABLE `ALTER <object>` statements, e.g `RENAME TO`, `SET (...)`
    pub alter_object_actions: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRename, KeywordTo],        SyntaxDispatchEntry::handler(1, |context| context.parse_alter_table_rename::<D>())),
      (&[KeywordSet, KeywordSchema],       SyntaxDispatchEntry::handler(2, |context| context.parse_alter_set_schema::<D>())),
      (&[KeywordSet, KeywordTablespace],   SyntaxDispatchEntry::handler(2, |context| context.parse_alter_set_tablespace::<D>())),
      (&[KeywordSet],                      SyntaxDispatchEntry::handler(1, |context| context.parse_alter_table_set::<D>(&D::parser_config().alter_table_set_options))),
      (&[KeywordOwner, KeywordTo],         SyntaxDispatchEntry::handler(2, |context| context.parse_alter_owner_to::<D>())),
    ]),

    // Actions for `ALTER DOMAIN name ...` (ISO SQL standard): SET DEFAULT, DROP DEFAULT, SET/DROP NOT NULL, DROP CONSTRAINT
    pub alter_domain_actions: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRename, KeywordTo],              SyntaxDispatchEntry::handler(2, |context| context.parse_alter_table_rename::<D>())),
      (&[KeywordSet, KeywordSchema],             SyntaxDispatchEntry::handler(2, |context| context.parse_alter_set_schema::<D>())),
      (&[KeywordOwner, KeywordTo],               SyntaxDispatchEntry::handler(2, |context| context.parse_alter_owner_to::<D>())),
      (&[KeywordSet, KeywordDefault],            SyntaxDispatchEntry::handler(2, |context| context.parse_alter_domain_set_default::<D>())),
      (&[KeywordSet, KeywordNot, KeywordNull],   SyntaxDispatchEntry::handler(3, |context| context.parse_alter_domain_set_not_null::<D>())),
      (&[KeywordDrop, KeywordDefault],           SyntaxDispatchEntry::handler(2, |context| context.parse_alter_domain_drop_default::<D>())),
      (&[KeywordDrop, KeywordNot, KeywordNull],  SyntaxDispatchEntry::handler(3, |context| context.parse_alter_domain_drop_not_null::<D>())),
      (&[KeywordAdd, KeywordConstraint],         SyntaxDispatchEntry::handler(2, |context| context.parse_alter_domain_add_constraint::<D>())),
      (&[KeywordDrop, KeywordConstraint],        SyntaxDispatchEntry::handler(2, |context| context.parse_alter_domain_drop_constraint::<D>())),
    ]),

    // Actions for `ALTER SEQUENCE name ...`, e.g `INCREMENT BY`, `RESTART [WITH]`, `OWNED BY`, `RENAME TO`
    pub alter_sequence_actions: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordRename, KeywordTo],    SyntaxDispatchEntry::handler(1, |context| context.parse_alter_table_rename::<D>())),
      (&[KeywordIncrement, KeywordBy], SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_increment_by::<D>())),
      (&[KeywordRestart],              SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_restart::<D>())),
      (&[KeywordOwned, KeywordBy],     SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_owned_by::<D>())),
      (&[KeywordOwner, KeywordTo],     SyntaxDispatchEntry::handler(1, |context| context.parse_alter_owner_to::<D>())),
      (&[KeywordSet, KeywordSchema],   SyntaxDispatchEntry::handler(2, |context| context.parse_alter_set_schema::<D>())),
      (&[KeywordMinvalue],             SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_minvalue::<D>())),
      (&[KeywordMaxvalue],             SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_maxvalue::<D>())),
      (&[KeywordNo, KeywordMinvalue],  SyntaxDispatchEntry::handler(2, |context| context.parse_alter_sequence_no_minvalue::<D>())),
      (&[KeywordNo, KeywordMaxvalue],  SyntaxDispatchEntry::handler(2, |context| context.parse_alter_sequence_no_maxvalue::<D>())),
      (&[KeywordCache],                SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_cache::<D>())),
      (&[KeywordCycle],                SyntaxDispatchEntry::keyword(1)),
      (&[KeywordNo, KeywordCycle],     SyntaxDispatchEntry::handler(2, |context| context.parse_alter_sequence_no_cycle::<D>())),
      (&[KeywordStartWith],            SyntaxDispatchEntry::handler(1, |context| context.parse_alter_sequence_start_with::<D>())),
    ]),

    /* CREATE TRIGGER post-ON & body */

    // Post-`ON table` properties for CREATE TRIGGER, e.g `FOR EACH ROW`, `REFERENCING`, `DEFERRABLE`
    pub create_trigger_post_on_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordFor],          SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_granularity::<D>())),
      (&[KeywordWhen],         SyntaxDispatchEntry::handler(2, |context| context.parse_trigger_when_clause::<D>())),
      (&[KeywordReferencing],  SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_referencing_clause::<D>())),
    ]),

    // Trigger body forms: `EXECUTE ...`, `BEGIN ... END`, `AS BEGIN ... END`
    pub create_trigger_body: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordExecute], SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_execute_body::<D>())),
      (&[KeywordBegin],   SyntaxDispatchEntry::handler(1, |context| context.parse_routine_begin_end_block::<D>())),
      (&[KeywordAs],      SyntaxDispatchEntry::handler(1, |context| context.parse_trigger_as_begin_body::<D>())),
    ]),

    /* TRUNCATE */

    // Postfix modifiers after `TRUNCATE [TABLE]`, e.g `IF EXISTS`, `ONLY`
    pub truncate_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordIf, KeywordExists], SyntaxDispatchEntry::handler(1, |context| context.parse_if_exists_clause::<D>())),
      (&[KeywordOnly],              SyntaxDispatchEntry::keyword(2)),
    ]),

    // Post-name properties for TRUNCATE, e.g `CASCADE`, `RESTRICT`, `RESTART IDENTITY`, `CONTINUE IDENTITY`
    pub truncate_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordCascade],  SyntaxDispatchEntry::handler(1, |context| context.parse_drop_behavior_clause::<D>())),
      (&[KeywordRestrict], SyntaxDispatchEntry::handler(1, |context| context.parse_drop_behavior_clause::<D>())),
    ]),

    /* EXPLAIN */

    // Options for EXPLAIN, e.g `ANALYZE`, `FORMAT ident`, `(ANALYZE, FORMAT JSON)`
    pub explain_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[LParen],         SyntaxDispatchEntry::handler(1, |context| context.parse_explain_parenthesized_options::<D>())),
      (&[KeywordAnalyze], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordFormat],  SyntaxDispatchEntry::handler(2, |context| context.parse_explain_format::<D>())),
    ]),

    /* Transactions */

    // Options for BEGIN, e.g isolation level, read mode, SQLite DEFERRED/IMMEDIATE/EXCLUSIVE
    pub begin_post_keyword: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Options for COMMIT, e.g `AND [NO] CHAIN`, `RELEASE`
    pub commit_post_keyword: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordAnd, KeywordChain],       SyntaxDispatchEntry::keyword(1)),
      (&[KeywordAnd, KeywordNo, KeywordChain], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordRelease],                 SyntaxDispatchEntry::keyword(1)),
      (&[KeywordNo, KeywordRelease],      SyntaxDispatchEntry::keyword(1)),
    ]),

    // Options for ROLLBACK, e.g `AND [NO] CHAIN`, `RELEASE`
    pub rollback_post_keyword: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordAnd, KeywordChain],       SyntaxDispatchEntry::keyword(1)),
      (&[KeywordAnd, KeywordNo, KeywordChain], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordRelease],                 SyntaxDispatchEntry::keyword(1)),
      (&[KeywordNo, KeywordRelease],      SyntaxDispatchEntry::keyword(1)),
    ]),

    /* Utility / Command options */

    // Prefix modifiers for SET, e.g `SESSION`, `LOCAL`, `GLOBAL`
    pub set_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordSession], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordLocal],   SyntaxDispatchEntry::keyword(1)),
      (&[KeywordGlobal],  SyntaxDispatchEntry::keyword(1)),
    ]),

    // Dialect-specific special SET forms, e.g `SET TRANSACTION ...`, `SET TIME ZONE ...`, `SET NAMES ...`
    pub set_special_forms: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // ISO SQL F111: SET TRANSACTION ISOLATION LEVEL {READ UNCOMMITTED|READ COMMITTED|REPEATABLE READ|SERIALIZABLE}
      (&[KeywordTransaction],              SyntaxDispatchEntry::handler(1, |context| context.parse_set_transaction_isolation::<D>())),
      // ISO SQL E141: SET CONSTRAINTS { ALL | name [, ...] } { DEFERRED | IMMEDIATE }
      (&[KeywordConstraints],              SyntaxDispatchEntry::handler(1, |context| context.parse_set_constraints::<D>())),
      // ISO SQL: SET TIME ZONE { zone_value | LOCAL }
      (&[KeywordTime, KeywordZone],        SyntaxDispatchEntry::handler(1, |context| context.parse_set_time_zone::<D>())),
      // ISO SQL: SET SCHEMA schema_name
      (&[KeywordSchema],                   SyntaxDispatchEntry::handler(1, |context| context.parse_set_schema::<D>())),
      // ISO SQL: SET CATALOG catalog_name
      (&[KeywordCatalog],                  SyntaxDispatchEntry::handler(1, |context| context.parse_set_catalog::<D>())),
      // ISO SQL: SET SESSION CHARACTERISTICS AS TRANSACTION ... (SESSION consumed by prefix modifier)
      (&[KeywordCharacteristics],          SyntaxDispatchEntry::handler(1, |context| context.parse_set_session_characteristics::<D>())),
      // ISO SQL: SET SESSION AUTHORIZATION user (SESSION consumed by prefix modifier)
      (&[KeywordAuthorization],            SyntaxDispatchEntry::handler(1, |context| context.parse_set_session_authorization::<D>())),
      // ISO SQL: SET NAMES charset_name
      (&[KeywordNames],                    SyntaxDispatchEntry::handler(1, |context| context.parse_set_names::<D>())),
      // ISO SQL: SET PATH path_specification
      (&[KeywordPath],                     SyntaxDispatchEntry::handler(1, |context| context.parse_set_path::<D>())),
      // ISO SQL: SET ROLE { role_name | NONE }
      (&[KeywordRole],                     SyntaxDispatchEntry::handler(1, |context| context.parse_set_role::<D>())),
      // ISO SQL F731: SET CONNECTION connection_name
      (&[KeywordConnection],               SyntaxDispatchEntry::handler(1, |context| context.parse_set_connection::<D>())),
    ]),

    // Optional object kind for USE, e.g `DATABASE`, `SCHEMA`
    pub use_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordDatabase], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordSchema],   SyntaxDispatchEntry::keyword(1)),
    ]),

    // Options / object kinds for DESCRIBE / DESC
    pub describe_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTable],    SyntaxDispatchEntry::keyword(1)),
      (&[KeywordView],     SyntaxDispatchEntry::keyword(1)),
      (&[KeywordSchema],   SyntaxDispatchEntry::keyword(1)),
      (&[KeywordDatabase], SyntaxDispatchEntry::keyword(1)),
      (&[KeywordFunction], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Post-table properties for ANALYZE
    pub analyze_post_table_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Post-table properties for VACUUM, e.g `INTO 'file'`
    pub vacuum_post_table_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordInto], SyntaxDispatchEntry::handler(1, |context| context.parse_into_expression::<D>())),
    ]),

    // Postfix modifiers for REFRESH, e.g `CONCURRENTLY`
    pub refresh_postfix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordConcurrently], SyntaxDispatchEntry::keyword(1)),
    ]),

    // Post-name properties for REFRESH, e.g `WITH DATA`, `WITH NO DATA`
    pub refresh_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordWith, KeywordData],              SyntaxDispatchEntry::handler(1, |context| context.parse_with_data_clause::<D>())),
      (&[KeywordWith, KeywordNo, KeywordData],   SyntaxDispatchEntry::handler(1, |context| context.parse_with_data_clause::<D>())),
    ]),

    // Prefix modifiers for CACHE, e.g `LAZY`
    pub cache_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Post-name properties for CACHE, e.g `OPTIONS (...)`
    pub cache_post_name_properties: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordOptions], SyntaxDispatchEntry::handler(1, |context| context.parse_ddl_parenthesized_options::<D>())),
    ]),

    // Options for KILL
    pub kill_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[]),

    // Options for LOAD, e.g `DATA`, `LOCAL`
    pub load_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordData],  SyntaxDispatchEntry::keyword(1)),
      (&[KeywordLocal], SyntaxDispatchEntry::keyword(2)),
    ]),

    // Prefix modifiers for SHOW, e.g `FULL`
    pub show_prefix_modifiers: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordFull], SyntaxDispatchEntry::keyword(1)),
    ]),

    // SHOW subject dispatch, e.g `TABLES`, `DATABASES`, `CREATE TABLE t`
    pub show_subjects: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordCreate], SyntaxDispatchEntry::handler(1, |context| context.parse_show_create_subject::<D>(&D::parser_config().showable_create_objects))),
    ]),

    // Object kinds recognized in `SHOW CREATE <object>`, e.g `TABLE`, `VIEW`, `FUNCTION`
    pub showable_create_objects: SyntaxKindSet = fn(top_level_database_object_keywords) {
      *top_level_database_object_keywords
    },

    // Post-subject clauses for SHOW, e.g `FROM`, `IN`, `LIKE`, `WHERE`, `LIMIT`, `OFFSET`
    pub show_post_subject: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordFrom],   SyntaxDispatchEntry::handler(10, |context| context.parse_show_in_or_from::<D>())),
      (&[KeywordIn],     SyntaxDispatchEntry::handler(10, |context| context.parse_show_in_or_from::<D>())),
      (&[KeywordLike],   SyntaxDispatchEntry::handler(20, |context| context.parse_show_like::<D>())),
      (&[KeywordWhere],  SyntaxDispatchEntry::handler(20, D::parse_where_clause)),
      (&[KeywordLimit],  SyntaxDispatchEntry::handler(30, D::parse_limit_clause)),
      (&[KeywordOffset], SyntaxDispatchEntry::handler(40, D::parse_offset_clause)),
    ]),

    // Object dispatch for `COMMENT ON <object> target IS expr`
    pub comment_objects: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordTable],                     SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordTable], node_kind: CommentTableStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordColumn],                    SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordColumn], node_kind: CommentColumnStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordView],                      SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordView], node_kind: CommentViewStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordMaterialized, KeywordView], SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordMaterialized, KeywordView], node_kind: CommentViewStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordIndex],                     SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordIndex], node_kind: CommentIndexStatement, target_kind: ObjectTargetKind::Table }))),
      (&[KeywordSchema],                    SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordSchema], node_kind: CommentSchemaStatement, target_kind: ObjectTargetKind::Schema }))),
      (&[KeywordDatabase],                  SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordDatabase], node_kind: CommentDatabaseStatement, target_kind: ObjectTargetKind::Database }))),
      (&[KeywordFunction],                  SyntaxDispatchEntry::handler(1, |context| context.parse_comment_object::<D>(&ObjectHandlerConfig { prefix: &[KeywordFunction], node_kind: CommentFunctionStatement, target_kind: ObjectTargetKind::Function }))),
    ]),

    // Pre-column properties for key constraints (USING method, NULLS DISTINCT, KEY/INDEX, inline name)
    // Pre-column properties for key constraints (USING method, NULLS DISTINCT, KEY/INDEX, ASC/DESC)
    pub key_constraint_pre_columns: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // ASC / DESC (column-level PRIMARY KEY sort order)
      (&[KeywordAsc],  SyntaxDispatchEntry::keyword(1)),
      (&[KeywordDesc], SyntaxDispatchEntry::keyword(1)),
      // NULLS [NOT] DISTINCT (Postgres UNIQUE)
      (&[KeywordNulls], SyntaxDispatchEntry::handler(1, |context| {
        context.eat_next_significant_token::<D>(); // NULLS
        context.eat_if::<D>(KeywordNot);
        context.eat_if::<D>(KeywordDistinct);
      })),
      // KEY / INDEX after UNIQUE (MySQL)
      (&[KeywordKey],   SyntaxDispatchEntry::keyword(1)),
      (&[KeywordIndex], SyntaxDispatchEntry::keyword(1)),
      // USING <method>
      (&[KeywordUsing], SyntaxDispatchEntry::handler(1, |context| {
        context.eat_next_significant_token::<D>(); // USING
        D::parse_identifier(context);
      })),
    ]),

    // Post-column properties for key constraints (INCLUDE, USING method)
    pub key_constraint_post_columns: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      // INCLUDE (<cols>)
      (&[KeywordInclude], SyntaxDispatchEntry::handler(1, |context| {
        context.eat_next_significant_token::<D>(); // INCLUDE
        if context.is_at_significant_kind::<D>(LParen) {
          D::parse_atom(context);
        }
      })),
      // USING <method> (can appear after columns too)
      (&[KeywordUsing], SyntaxDispatchEntry::handler(1, |context| {
        context.eat_next_significant_token::<D>(); // USING
        D::parse_identifier(context);
      })),
    ]),

    // Table-level constraints, inline indexes, and inline `LIKE` inside `CREATE TABLE (...)`
    pub table_constraints: SyntaxDispatchTable = SyntaxDispatchTable::from_entries(&[
      (&[KeywordLike],       SyntaxDispatchEntry::handler(1, |context| context.parse_create_table_like::<D>())),
      (&[KeywordConstraint], SyntaxDispatchEntry::handler(1, |context| context.parse_table_named_constraint::<D>(&D::parser_config().table_constraints))),
      (&[KeywordPrimaryKey], SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_primary_key_constraint::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: Some(&config.constraint_modifiers),
        })
      })),
      (&[KeywordForeignKey], SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_foreign_key_constraint::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: Some(&config.constraint_modifiers),
        })
      })),
      (&[KeywordUnique],     SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_unique_constraint::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: Some(&config.constraint_modifiers),
        })
      })),
      (&[KeywordCheck],      SyntaxDispatchEntry::handler(1, |context| context.parse_table_check_constraint::<D>(&D::parser_config().constraint_modifiers))),
      (&[KeywordExclude],    SyntaxDispatchEntry::handler(1, |context| context.parse_table_exclude_constraint::<D>(&D::parser_config().constraint_modifiers))),
      (&[KeywordIndex],      SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_index_definition::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: None,
        })
      })),
      (&[KeywordKey],        SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_index_definition::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: None,
        })
      })),
      (&[KeywordFulltext],   SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_index_definition::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: None,
        })
      })),
      (&[KeywordSpatial],    SyntaxDispatchEntry::handler(1, |context| {
        let config = D::parser_config();
        context.parse_table_index_definition::<D>(&KeyConstraintConfig {
          pre_columns: &config.key_constraint_pre_columns,
          post_columns: &config.key_constraint_post_columns,
          constraint_modifiers: None,
        })
      })),
      // ISO SQL T151: PERIOD FOR SYSTEM_TIME (begin_col, end_col) temporal period
      (&[KeywordPeriod, KeywordFor], SyntaxDispatchEntry::handler(1, |context| context.parse_period_for_system_time::<D>())),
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
