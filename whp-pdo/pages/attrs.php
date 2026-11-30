<?php
// The attributes a fresh SQLite connection gives, and the engine's version behind two of them.
$p = new PDO('sqlite::memory:');
$names = ['ATTR_AUTOCOMMIT', 'ATTR_PREFETCH', 'ATTR_TIMEOUT', 'ATTR_ERRMODE', 'ATTR_SERVER_VERSION', 'ATTR_CLIENT_VERSION',
    'ATTR_SERVER_INFO', 'ATTR_CONNECTION_STATUS', 'ATTR_CASE', 'ATTR_CURSOR_NAME', 'ATTR_CURSOR', 'ATTR_ORACLE_NULLS',
    'ATTR_PERSISTENT', 'ATTR_STATEMENT_CLASS', 'ATTR_FETCH_TABLE_NAMES', 'ATTR_FETCH_CATALOG_NAMES', 'ATTR_DRIVER_NAME',
    'ATTR_STRINGIFY_FETCHES', 'ATTR_MAX_COLUMN_LEN', 'ATTR_EMULATE_PREPARES', 'ATTR_DEFAULT_FETCH_MODE', 'ATTR_DEFAULT_STR_PARAM'];
foreach ($names as $n) {
    echo str_pad($n, 30);
    try { echo var_export($p->getAttribute(constant("PDO::$n")), true); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(); }
    echo "\n";
}
foreach (['ATTR_OPEN_FLAGS', 'ATTR_READONLY_STATEMENT', 'ATTR_EXTENDED_RESULT_CODES', 'ATTR_BUSY_STATEMENT', 'ATTR_EXPLAIN_STATEMENT', 'ATTR_TRANSACTION_MODE'] as $n) {
    echo str_pad("Pdo\\Sqlite::$n", 40);
    try { echo var_export($p->getAttribute(constant("Pdo\\Sqlite::$n")), true); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(); }
    echo "\n";
}
echo "sqlite_version(): ", $p->query('select sqlite_version()')->fetchColumn(), "\n";
var_dump($p->getAttribute(PDO::ATTR_SERVER_VERSION) === $p->query('select sqlite_version()')->fetchColumn());
var_dump(PDO::FETCH_ASSOC, PDO::PARAM_STR, PDO::ERR_NONE, PDO::PARAM_INPUT_OUTPUT, Pdo\Sqlite::DETERMINISTIC, Pdo\Sqlite::IGNORE);
var_dump(defined('PDO::SQLITE_DETERMINISTIC'), defined('PDO::FETCH_NUM'), class_exists('PDORow'), class_exists('Pdo\Mysql'));
