<?php
// The attributes a fresh PostgreSQL connection gives, and the server's and libpq's versions behind two of them.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$names = ['ATTR_AUTOCOMMIT', 'ATTR_PREFETCH', 'ATTR_TIMEOUT', 'ATTR_ERRMODE', 'ATTR_SERVER_VERSION', 'ATTR_CLIENT_VERSION',
    'ATTR_SERVER_INFO', 'ATTR_CONNECTION_STATUS', 'ATTR_CASE', 'ATTR_CURSOR_NAME', 'ATTR_CURSOR', 'ATTR_ORACLE_NULLS',
    'ATTR_PERSISTENT', 'ATTR_STATEMENT_CLASS', 'ATTR_FETCH_TABLE_NAMES', 'ATTR_FETCH_CATALOG_NAMES', 'ATTR_DRIVER_NAME',
    'ATTR_STRINGIFY_FETCHES', 'ATTR_MAX_COLUMN_LEN', 'ATTR_EMULATE_PREPARES', 'ATTR_DEFAULT_FETCH_MODE', 'ATTR_DEFAULT_STR_PARAM'];
foreach ($names as $n) {
    echo str_pad($n, 30);
    try { $v = $p->getAttribute(constant("PDO::$n"));
        if ($n === "ATTR_SERVER_INFO") { $pid = (int) $p->query("select pg_backend_pid()")->fetchColumn(); $v = substr($v, 0, 5) . "<the backend pid>" . substr($v, strpos($v, ";")); }
        echo var_export($v, true); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(); }
    echo "\n";
}
foreach (['ATTR_DISABLE_PREPARES', 'ATTR_RESULT_MEMORY_SIZE'] as $n) {
    echo str_pad("Pdo\\Pgsql::$n", 40);
    try { echo var_export($p->getAttribute(constant("Pdo\\Pgsql::$n")), true); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(); }
    echo "\n";
}
echo "server_version: ", $p->query('show server_version')->fetchColumn(), "\n";
var_dump($p->getAttribute(PDO::ATTR_SERVER_VERSION) === $p->query('show server_version')->fetchColumn());
var_dump(PDO::FETCH_ASSOC, PDO::PARAM_STR, PDO::ERR_NONE, PDO::PARAM_INPUT_OUTPUT, Pdo\Pgsql::ATTR_DISABLE_PREPARES);
var_dump(defined('PDO::PGSQL_ATTR_DISABLE_PREPARES'), defined('PDO::FETCH_NUM'), class_exists('PDORow'), class_exists('Pdo\Pgsql'));
