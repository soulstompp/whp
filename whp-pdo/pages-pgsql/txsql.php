<?php
// Transactions beside SQL: inTransaction after an error inside one, commit and rollBack of an aborted
// transaction, savepoints by SQL, the other spellings of BEGIN and COMMIT, and a commit that fails.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$p->exec('create temp table t (a int primary key)');
$p->exec('create temp table d (a int unique deferrable initially deferred)');
function step_ok($p, $label, $r) {
    echo str_pad($label, 44), var_export($r, true), ' | in=', var_export($p->inTransaction(), true), "\n";
}
function step_bad($p, $label, Throwable $t) {
    echo str_pad($label, 44), get_class($t), ': ', implode(' / ', explode("\n", $t->getMessage())), ' | in=', var_export($p->inTransaction(), true), "\n";
}
function cnt($p) { $s = $p->prepare('select count(*) from t'); $s->execute(); return $s->fetchColumn(); }
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('insert into t values (1)'); step_ok($p, 'insert 1', $r); } catch (Throwable $t) { step_bad($p, 'insert 1', $t); }
try { $r = $p->exec('insert into t values (1)'); step_ok($p, 'insert 1 again', $r); } catch (Throwable $t) { step_bad($p, 'insert 1 again', $t); }
try { $r = cnt($p); step_ok($p, 'select in the aborted transaction', $r); } catch (Throwable $t) { step_bad($p, 'select in the aborted transaction', $t); }
try { $r = $p->commit(); step_ok($p, 'commit the aborted transaction', $r); } catch (Throwable $t) { step_bad($p, 'commit the aborted transaction', $t); }
try { $r = cnt($p); step_ok($p, 'count', $r); } catch (Throwable $t) { step_bad($p, 'count', $t); }
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('insert into t values (2)'); step_ok($p, 'insert 2', $r); } catch (Throwable $t) { step_bad($p, 'insert 2', $t); }
try { $r = $p->exec('select 1/0'); step_ok($p, 'bad statement', $r); } catch (Throwable $t) { step_bad($p, 'bad statement', $t); }
try { $r = $p->rollBack(); step_ok($p, 'rollBack the aborted transaction', $r); } catch (Throwable $t) { step_bad($p, 'rollBack the aborted transaction', $t); }
try { $r = cnt($p); step_ok($p, 'count', $r); } catch (Throwable $t) { step_bad($p, 'count', $t); }
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('insert into t values (3)'); step_ok($p, 'insert 3', $r); } catch (Throwable $t) { step_bad($p, 'insert 3', $t); }
try { $r = $p->exec('savepoint s'); step_ok($p, 'savepoint s', $r); } catch (Throwable $t) { step_bad($p, 'savepoint s', $t); }
try { $r = $p->exec('insert into t values (3)'); step_ok($p, 'insert 3 again', $r); } catch (Throwable $t) { step_bad($p, 'insert 3 again', $t); }
try { $r = $p->exec('rollback to savepoint s'); step_ok($p, 'rollback to s', $r); } catch (Throwable $t) { step_bad($p, 'rollback to s', $t); }
try { $r = $p->exec('insert into t values (4)'); step_ok($p, 'insert 4', $r); } catch (Throwable $t) { step_bad($p, 'insert 4', $t); }
try { $r = $p->exec('release savepoint s'); step_ok($p, 'release s', $r); } catch (Throwable $t) { step_bad($p, 'release s', $t); }
try { $r = $p->exec('release savepoint s'); step_ok($p, 'release s again', $r); } catch (Throwable $t) { step_bad($p, 'release s again', $t); }
try { $r = $p->rollBack(); step_ok($p, 'rollBack', $r); } catch (Throwable $t) { step_bad($p, 'rollBack', $t); }
try { $r = cnt($p); step_ok($p, 'count', $r); } catch (Throwable $t) { step_bad($p, 'count', $t); }
try { $r = $p->exec('savepoint x'); step_ok($p, 'savepoint outside a transaction', $r); } catch (Throwable $t) { step_bad($p, 'savepoint outside a transaction', $t); }
try { $r = $p->exec('START TRANSACTION ISOLATION LEVEL SERIALIZABLE'); step_ok($p, 'exec START TRANSACTION', $r); } catch (Throwable $t) { step_bad($p, 'exec START TRANSACTION', $t); }
try { $r = $p->query('show transaction_isolation')->fetchColumn(); step_ok($p, 'current isolation', $r); } catch (Throwable $t) { step_bad($p, 'current isolation', $t); }
try { $r = $p->exec('END'); step_ok($p, 'exec END', $r); } catch (Throwable $t) { step_bad($p, 'exec END', $t); }
try { $r = $p->exec('BEGIN'); step_ok($p, 'exec BEGIN', $r); } catch (Throwable $t) { step_bad($p, 'exec BEGIN', $t); }
try { $r = $p->exec('ABORT'); step_ok($p, 'exec ABORT', $r); } catch (Throwable $t) { step_bad($p, 'exec ABORT', $t); }
try { $r = $p->exec('COMMIT'); step_ok($p, 'exec COMMIT with none', $r); } catch (Throwable $t) { step_bad($p, 'exec COMMIT with none', $t); }
try { $r = $p->exec('ROLLBACK'); step_ok($p, 'exec ROLLBACK with none', $r); } catch (Throwable $t) { step_bad($p, 'exec ROLLBACK with none', $t); }
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('ROLLBACK'); step_ok($p, 'exec ROLLBACK inside', $r); } catch (Throwable $t) { step_bad($p, 'exec ROLLBACK inside', $t); }
try { $r = $p->rollBack(); step_ok($p, 'rollBack after it', $r); } catch (Throwable $t) { step_bad($p, 'rollBack after it', $t); }
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('BEGIN'); step_ok($p, 'exec BEGIN inside', $r); } catch (Throwable $t) { step_bad($p, 'exec BEGIN inside', $t); }
try { $r = $p->commit(); step_ok($p, 'commit', $r); } catch (Throwable $t) { step_bad($p, 'commit', $t); }
echo "-- a commit that fails on a deferred constraint\n";
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('insert into d values (1), (1)'); step_ok($p, 'insert 1, 1 into the deferred table', $r); } catch (Throwable $t) { step_bad($p, 'insert 1, 1 into the deferred table', $t); }
try { $r = $p->commit(); step_ok($p, 'commit', $r); } catch (Throwable $t) { step_bad($p, 'commit', $t); }
try { $r = $p->query('select count(*) from d')->fetchColumn(); step_ok($p, 'count of d', $r); } catch (Throwable $t) { step_bad($p, 'count of d', $t); }
echo "-- the same by SQL\n";
try { $r = $p->exec('BEGIN'); step_ok($p, 'exec BEGIN', $r); } catch (Throwable $t) { step_bad($p, 'exec BEGIN', $t); }
try { $r = $p->exec('insert into d values (2), (2)'); step_ok($p, 'insert 2, 2', $r); } catch (Throwable $t) { step_bad($p, 'insert 2, 2', $t); }
try { $r = $p->exec('COMMIT'); step_ok($p, 'exec COMMIT', $r); } catch (Throwable $t) { step_bad($p, 'exec COMMIT', $t); }
echo "-- the server's own state, beside PDO's\n";
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->query('select pg_current_xact_id_if_assigned() is null')->fetchColumn(); step_ok($p, 'xact id assigned', $r); } catch (Throwable $t) { step_bad($p, 'xact id assigned', $t); }
try { $r = $p->commit(); step_ok($p, 'commit', $r); } catch (Throwable $t) { step_bad($p, 'commit', $t); }
echo "-- set transaction outside one\n";
try { $r = $p->exec('set transaction read only'); step_ok($p, 'set transaction read only', $r); } catch (Throwable $t) { step_bad($p, 'set transaction read only', $t); }
echo "-- read only transaction\n";
try { $r = $p->beginTransaction(); step_ok($p, 'begin', $r); } catch (Throwable $t) { step_bad($p, 'begin', $t); }
try { $r = $p->exec('set transaction read only'); step_ok($p, 'set transaction read only', $r); } catch (Throwable $t) { step_bad($p, 'set transaction read only', $t); }
try { $r = $p->exec('insert into t values (9)'); step_ok($p, 'insert into a temp table', $r); } catch (Throwable $t) { step_bad($p, 'insert into a temp table', $t); }
try { $r = $p->exec('create table public.whp_ro (a int)'); step_ok($p, 'create a table', $r); } catch (Throwable $t) { step_bad($p, 'create a table', $t); }
try { $r = $p->rollBack(); step_ok($p, 'rollBack', $r); } catch (Throwable $t) { step_bad($p, 'rollBack', $t); }
echo "-- a transaction open when the PDO goes away\n";
$q = new PDO($dsn);
$q->beginTransaction();
$pid = $q->query('select pg_backend_pid()')->fetchColumn();
unset($q);
usleep(100000);
try { $r = $p->query("select count(*) from pg_stat_activity where pid = $pid")->fetchColumn(); step_ok($p, 'the session is gone', $r); } catch (Throwable $t) { step_bad($p, 'the session is gone', $t); }