use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::OreqlStringPool;

/// Truncated-prefix and malformed-input stress test: parser must never panic or loop infinitely
#[test]
fn truncated_and_malformed_inputs_never_panic() {
  let corpus = [
    "SELECT CASE WHEN a > 1 THEN CAST(b AS DATE FORMAT 'YYYY') ELSE 0 END FROM t WHERE x IN (1, 2)",
    "CREATE TABLE IF NOT EXISTS t (id INT PRIMARY KEY, name VARCHAR(255) NOT NULL)",
    "CREATE VIEW v (a) WITH (security_barrier = true) AS SELECT 1",
    "CREATE INDEX CONCURRENTLY idx ON t USING btree (a COLLATE utf8 DESC NULLS LAST)",
    "CREATE FUNCTION IF NOT EXISTS f(x INT DEFAULT 0) RETURNS INT BEGIN SELECT CASE WHEN 1 THEN 2 END; END",
    "CREATE TRIGGER trg AFTER UPDATE OF a, b ON t FOR EACH ROW EXECUTE FUNCTION fn()",
    "CREATE SEQUENCE s AS BIGINT START WITH 1 INCREMENT = 2 NO CYCLE",
    "CREATE TYPE mood AS ENUM ('sad', 'happy')",
    "CREATE TYPE ssn FROM VARCHAR(11) NOT NULL",
    "ALTER TABLE IF EXISTS ONLY t ADD COLUMN c INT, RENAME COLUMN a TO b",
    "DROP MATERIALIZED VIEW IF EXISTS mv CASCADE",
    "TRUNCATE TABLE IF EXISTS ONLY t CASCADE",
    "GRANT SELECT (a, b) ON TABLE t TO 'alice'@'localhost' WITH GRANT OPTION",
    "REVOKE GRANT OPTION FOR SELECT ON SCHEMA s FROM user1 CASCADE",
    "BEGIN TRANSACTION; COMMIT RELEASE; ROLLBACK WORK TO SAVEPOINT sp1",
    "EXPLAIN (ANALYZE, BUFFERS, FORMAT JSON) SELECT 1",
    "SHOW FULL TABLES FROM db LIKE 'a%'",
    "EXECUTE IMMEDIATE 'SELECT 1' INTO x USING y",
    "FETCH NEXT FROM cur",
    "COMMENT ON COLUMN users.email IS 'primary'",
    "COPY INTO target FROM (SELECT 1)",
    "REFRESH MATERIALIZED VIEW CONCURRENTLY mv WITH NO DATA",
    "VACUUM main INTO 'backup.db'",
    "LOAD DATA LOCAL '/tmp/a.csv' INTO TABLE t",
    "SET GLOBAL a = 1, b = 2",
    "(((",
    "SELECT (((((",
    "CREATE TABLE ((((",
    "CASE END",
    "GRANT ON TO",
    "COMMENT ON",
    "ALTER",
    "DROP",
    "EXPLAIN (",
    "OVERLAY('a' WRONG 'b'",
    "SELECT SUM(a) OVER (ROWS BETWEEN UNBOUNDED AND CURRENT ROW EXCLUDE NO)",
  ];

  for sql in corpus {
    for (byte_idx, _) in sql.char_indices() {
      let prefix = &sql[..byte_idx];
      let pool = OreqlStringPool::new(prefix);
      let mut ctx = ParserContext::new(&pool);
      TestBaseDialect::parse_statement(&mut ctx);
    }
    let pool = OreqlStringPool::new(sql);
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
  }
}
