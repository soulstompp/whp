<?php
// quote() on PostgreSQL: plain text, quotes, backslashes, a NUL byte, bytes not UTF-8, each PARAM_*,
// with standard_conforming_strings on and off, and each quoted string read back by the server.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$strings = ['plain', "it's", "''", '', 'é', "back\\slash", "\\'", "a\0b", "\0", "\xff", "a\xc3", "\xc3\xa9", "tab\there", "new\nline", '$$', '?', ':x', '"', 'E\'x\''];
function hx($s) { $o = ''; for ($i = 0; $i < strlen($s); $i++) { $o .= sprintf('%02x', ord($s[$i])); } return $o; }
function q($p, $v, $t = null) {
    try {
        $r = $t === null ? $p->quote($v) : $p->quote($v, $t);
        $back = null;
        if ($r !== false) {
            try { $st = $p->prepare("select $r"); $st->execute(); $b = $st->fetchColumn(); $back = var_export($b, true); }
            catch (PDOException $e) { $back = 'error: ' . implode(' / ', explode("\n", $e->getMessage())); }
        }
        return var_export($r, true) . '  back: ' . ($back ?? '-');
    } catch (Throwable $e) { return get_class($e) . ': ' . $e->getMessage(); }
}
foreach (['on', 'off'] as $scs) {
    $p->exec("set standard_conforming_strings = $scs");
    echo "######## standard_conforming_strings $scs\n";
    foreach ($strings as $v) echo str_pad(hx($v), 12), ' ', q($p, $v), "\n";
    echo "-- PARAM_LOB\n";
    foreach (['x', "a\0b", "\xff", "it's", "back\\slash", ''] as $v) echo str_pad(hx($v), 12), ' ', q($p, $v, PDO::PARAM_LOB), "\n";
}
$p->exec('set standard_conforming_strings = on');
echo "-- each PARAM_*\n";
foreach (['PARAM_NULL' => PDO::PARAM_NULL, 'PARAM_INT' => PDO::PARAM_INT, 'PARAM_STR' => PDO::PARAM_STR, 'PARAM_LOB' => PDO::PARAM_LOB,
          'PARAM_STMT' => PDO::PARAM_STMT, 'PARAM_BOOL' => PDO::PARAM_BOOL, 'PARAM_STR|NATL' => PDO::PARAM_STR | PDO::PARAM_STR_NATL,
          'PARAM_STR_CHAR' => PDO::PARAM_STR_CHAR, '99' => 99] as $n => $t) {
    foreach (['5', 'abc', "it's", '', 't'] as $v) echo str_pad($n, 16), str_pad(var_export($v, true), 8), q($p, $v, $t), "\n";
}
echo "-- values that are not strings\n";
foreach ([5, 1.5, true, false] as $v) {
    try { var_dump($p->quote($v)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
