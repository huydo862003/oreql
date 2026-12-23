use std::sync::LazyLock;

use crate::OreqlSyntaxKind::{
  KeywordA, KeywordBitmap, KeywordBody, KeywordBreadth, KeywordColumns, KeywordCompile,
  KeywordCompute, KeywordConnectByRoot, KeywordConstraints, KeywordDenseRank, KeywordDepth,
  KeywordDisable, KeywordEnable, KeywordFlashback, KeywordIdentified, KeywordJsonTable,
  KeywordLink, KeywordLog, KeywordMatchRecognize, KeywordMinus, KeywordModel, KeywordMultiset,
  KeywordNocache, KeywordNocycle, KeywordNovalidate, KeywordOnline, KeywordOrderSiblingsBy,
  KeywordPackage, KeywordParallel, KeywordPath, KeywordPrior, KeywordPublic, KeywordPurge,
  KeywordRefresh, KeywordReverse, KeywordSearch, KeywordStatistics, KeywordSynonym,
  KeywordVersions,
};
use crate::base_dialect::DialectTokenizerConfig;
use crate::dialects::OracleDialect;

pub static ORACLE_TOKENIZER_CONFIG: LazyLock<DialectTokenizerConfig<OracleDialect>> =
  LazyLock::new(|| {
    let base = DialectTokenizerConfig::<OracleDialect>::default();
    DialectTokenizerConfig::builder()
      .with_keywords(base.keywords.extend(&[
        (b"A", KeywordA),
        (b"MINUS", KeywordMinus),
        (b"PRIOR", KeywordPrior),
        (b"FLASHBACK", KeywordFlashback),
        (b"PACKAGE", KeywordPackage),
        (b"ENABLE", KeywordEnable),
        (b"DISABLE", KeywordDisable),
        (b"COMPILE", KeywordCompile),
        (b"NOVALIDATE", KeywordNovalidate),
        (b"CONSTRAINTS", KeywordConstraints),
        (b"PURGE", KeywordPurge),
        (b"NOCACHE", KeywordNocache),
        (b"NOCYCLE", KeywordNocycle),
        (b"CONNECT_BY_ROOT", KeywordConnectByRoot),
        (
          b"ORDER SIBLINGS BY",
          KeywordOrderSiblingsBy,
        ),
        (b"JSON_TABLE", KeywordJsonTable),
        (b"SEARCH", KeywordSearch),
        (b"DEPTH", KeywordDepth),
        (b"BREADTH", KeywordBreadth),
        (b"MULTISET", KeywordMultiset),
        (b"LINK", KeywordLink),
        (b"BITMAP", KeywordBitmap),
        (b"REVERSE", KeywordReverse),
        (b"ONLINE", KeywordOnline),
        (b"PARALLEL", KeywordParallel),
        (b"REFRESH", KeywordRefresh),
        (b"STATISTICS", KeywordStatistics),
        (b"SYNONYM", KeywordSynonym),
        (b"PUBLIC", KeywordPublic),
        (b"IDENTIFIED", KeywordIdentified),
        (b"LOG", KeywordLog),
        (
          b"MATCH_RECOGNIZE",
          KeywordMatchRecognize,
        ),
        (b"DENSE_RANK", KeywordDenseRank),
        (b"VERSIONS", KeywordVersions),
        (b"MODEL", KeywordModel),
        (b"COLUMNS", KeywordColumns),
        (b"COMPUTE", KeywordCompute),
        (b"PATH", KeywordPath),
        (b"BODY", KeywordBody),
      ]))
      .build()
  });
