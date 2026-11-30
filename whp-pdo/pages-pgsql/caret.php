<?php
// Where libpq's LINE and caret fall: a syntax error at each place of lines of each length.
$p = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny');
function at($p, $sql) {
    try { $p->exec($sql); echo "no error\n"; }
    catch (PDOException $e) { $m = $e->errorInfo[2]; echo substr($m, strpos($m, "\n") + 1), "\n"; }
}
for ($a = 0; $a <= 44; $a++) {
    for ($b = 0; $b <= 44; $b += 2) {
        at($p, 'select ' . str_repeat('x,', $a) . '1 1' . str_repeat(',y', $b));
    }
}
foreach ([5, 25, 50, 51, 52, 53, 60, 70] as $a) {
    at($p, "select 1,\n" . str_repeat('x,', $a) . "1 1\n, 2");
    at($p, "select\t'é'," . str_repeat("'á',", $a) . "1 1, 2");
}
