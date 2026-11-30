<?php
// Transactions: the methods, their errors, and SQL that opens or ends one behind PDO's back.
$p = new PDO('sqlite::memory:');
$p->exec('create table t (a)');
function t($label, $p, $what) {
    echo "-- $label\n";
    try {
        var_dump(match ($what) {
            'in' => $p->inTransaction(),
            'begin' => $p->beginTransaction(),
            'commit' => $p->commit(),
            'rollBack' => $p->rollBack(),
            'count' => $p->query('select count(*) from t')->fetchColumn(),
            default => $p->exec($what),
        });
    } catch (Throwable $t) {
        echo get_class($t), ': ', $t->getMessage(), "\n";
        var_dump($t->getCode(), $t instanceof PDOException ? $t->errorInfo : null);
    }
}
t('in at start', $p, 'in');
t('commit with none', $p, 'commit');
t('rollBack with none', $p, 'rollBack');
t('begin', $p, 'begin');
t('in', $p, 'in');
t('begin again', $p, 'begin');
t('insert', $p, 'insert into t values (1)');
t('rollBack', $p, 'rollBack');
t('count', $p, 'count');
t('begin', $p, 'begin');
t('insert', $p, 'insert into t values (2)');
t('commit', $p, 'commit');
t('count', $p, 'count');
t('exec BEGIN', $p, 'BEGIN');
t('in after exec BEGIN', $p, 'in');
t('beginTransaction inside SQL BEGIN', $p, 'begin');
t('exec COMMIT', $p, 'COMMIT');
t('in after exec COMMIT', $p, 'in');
t('begin', $p, 'begin');
t('exec COMMIT inside', $p, 'COMMIT');
t('in', $p, 'in');
t('commit', $p, 'commit');
t('begin', $p, 'begin');
t('savepoint', $p, 'SAVEPOINT s');
t('insert', $p, 'insert into t values (3)');
t('rollback to', $p, 'ROLLBACK TO s');
t('commit', $p, 'commit');
t('count', $p, 'count');
t('changes after', $p, 'select 1');
var_dump($p->getAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE));
var_dump($p->setAttribute(Pdo\Sqlite::ATTR_TRANSACTION_MODE, Pdo\Sqlite::TRANSACTION_MODE_IMMEDIATE));
t('begin immediate', $p, 'begin');
t('in', $p, 'in');
t('commit', $p, 'commit');
echo "-- a transaction left open at the end\n";
$p->beginTransaction();
$p->exec('insert into t values (4)');
echo "end\n";
