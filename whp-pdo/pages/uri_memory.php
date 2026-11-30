<?php
// A DSN naming a URI: an in-memory database of each connection's own.
$p = new PDO('sqlite:file:mine?mode=memory');
$p->exec('create table t (a)');
$p->exec('insert into t values (1), (2)');
var_dump($p->query('select a from t')->fetchAll(PDO::FETCH_COLUMN));
$q = new PDO('sqlite:file:mine?mode=memory');
try {
    $q->query('select a from t');
} catch (PDOException $e) {
    echo $e->getMessage(), "\n";
}
