<?php
// Transactions on PostgreSQL: the methods, SQL's own BEGIN and COMMIT, and inTransaction() as the
// server holds it.
$p = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo', 'kenny');
function failed(Throwable $t) {
    echo get_class($t), ' code=', var_export($t->getCode(), true), ': ', $t->getMessage(), "\n";
}
$p->exec('create temp table t (a int)');
var_dump($p->inTransaction(), $p->beginTransaction(), $p->inTransaction());
var_dump($p->exec('insert into t values (1), (2)'), $p->rollBack(), $p->inTransaction());
var_dump($p->query('select count(*) from t')->fetchColumn());
var_dump($p->beginTransaction(), $p->exec('insert into t values (3)'), $p->commit(), $p->inTransaction());
var_dump($p->query('select count(*) from t')->fetchColumn());
var_dump($p->exec('BEGIN'), $p->inTransaction());
try { $p->beginTransaction(); } catch (PDOException $e) { failed($e); }
var_dump($p->inTransaction(), $p->exec('insert into t values (4)'), $p->commit(), $p->inTransaction());
try { $p->commit(); } catch (PDOException $e) { failed($e); }
try { $p->rollBack(); } catch (PDOException $e) { failed($e); }
var_dump($p->beginTransaction(), $p->exec('COMMIT'), $p->inTransaction());
var_dump($p->beginTransaction(), $p->exec('ROLLBACK'), $p->inTransaction());
try { $p->rollBack(); } catch (PDOException $e) { failed($e); }
var_dump($p->exec('START TRANSACTION'), $p->inTransaction(), $p->rollBack(), $p->inTransaction());
var_dump($p->query('select count(*), sum(a) from t')->fetch(PDO::FETCH_NUM));
// A transaction a second PDO cannot see until it is committed.
$q = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo', 'kenny');
$p->exec('create table if not exists tx_seen (a int)');
$p->exec('truncate tx_seen');
$p->beginTransaction();
$p->exec('insert into tx_seen values (1)');
var_dump($q->query('select count(*) from tx_seen')->fetchColumn());
$p->commit();
var_dump($q->query('select count(*) from tx_seen')->fetchColumn());
$p->exec('drop table tx_seen');
echo "done\n";
