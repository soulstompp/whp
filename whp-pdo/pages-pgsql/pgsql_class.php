<?php
// Pdo\Pgsql: its class, its constants and the methods it declares, the class PDO::connect gives,
// and a page's class extending it.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new Pdo\Pgsql($dsn);
var_dump(get_class($p), get_parent_class($p), $p instanceof PDO, class_exists('Pdo\Pgsql'));
foreach (['ATTR_DISABLE_PREPARES', 'ATTR_RESULT_MEMORY_SIZE'] as $c) var_dump(constant("Pdo\\Pgsql::$c"));
foreach (['escapeIdentifier', 'copyFromArray', 'copyFromFile', 'copyToArray', 'copyToFile', 'lobCreate', 'lobOpen', 'lobUnlink',
          'getNotify', 'getPid', 'setNoticeCallback', 'query', 'GETPID', 'nope'] as $m) {
    echo str_pad($m, 20), var_export(method_exists($p, $m), true), ' ', var_export(method_exists('Pdo\Pgsql', $m), true), "\n";
}
var_dump(method_exists('PDO', 'getPid'), extension_loaded('pdo_pgsql'), extension_loaded('PDO_PGSQL'), phpversion('pdo_pgsql'));
var_dump(get_class(PDO::connect($dsn)), get_class(Pdo\Pgsql::connect($dsn)));
class Mine extends Pdo\Pgsql {}
var_dump(get_class(Mine::connect($dsn)), get_class(new Mine($dsn)), (new Mine($dsn)) instanceof Pdo\Pgsql);
var_dump(get_class($p->query('select 1')), $p->query('select 1 as one')->fetch(PDO::FETCH_ASSOC));
