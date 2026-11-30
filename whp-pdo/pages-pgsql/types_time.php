<?php
// Each date and time type as a PHP value, by var_dump under the default attributes and under
// ATTR_STRINGIFY_FETCHES: in the session's own TimeZone, under UTC set two ways, and reset.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$s = new PDO($dsn, null, null, [PDO::ATTR_STRINGIFY_FETCHES => true]);
function show($p, $s, $expr) {
    echo "== $expr\n";
    try {
        echo 'default:     '; var_dump($p->query("select $expr as v")->fetchColumn());
        echo 'stringify:   '; var_dump($s->query("select $expr as v")->fetchColumn());
    } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
}
$exprs = ["'2026-11-28'::date", "'0001-01-01 BC'::date", "'infinity'::date", "'13:45:06.123456'::time", "'24:00'::time",
    "'13:45:06+05:30'::timetz", "'2026-11-28 13:45:06.5'::timestamp", "'2026-07-01 00:00:00'::timestamp(0)",
    "'2026-11-28 13:45:06.123456+00'::timestamptz", "'2026-07-01 12:00:00+00'::timestamptz", "'-infinity'::timestamptz",
    "'1 year 2 mons 3 days 04:05:06.7'::interval", "'-1 day'::interval", "'P1Y2M'::interval", "'0'::interval"];
echo "#### the session's own TimeZone\n";
var_dump($p->query("select current_setting('TimeZone')")->fetchColumn());
foreach (["'2026-07-02 12:00:00+00'::timestamptz", "'2026-11-29 13:45:06.123456+00'::timestamptz", "'2026-07-02 12:00'::timestamp", "'2026-07-02 12:00+02'::timestamptz::text", "current_setting('DateStyle')"] as $e) show($p, $s, $e);
foreach (['UTC', 'Etc/UTC'] as $tz) {
    $p->exec("SET TimeZone = '$tz'"); $s->exec("SET TimeZone = '$tz'");
    echo "#### TimeZone $tz\n";
    foreach ($exprs as $e) show($p, $s, $e);
}
echo "#### SET TimeZone through the DSN's options\n";
$o = new PDO($dsn . ";options='-c TimeZone=UTC'");
var_dump($o->query("select '2026-07-01 13:45:06+00'::timestamptz")->fetchColumn());
echo "#### RESET TimeZone, back to the session's own\n";
$p->exec('RESET TimeZone');
var_dump($p->query("select current_setting('TimeZone'), '2026-07-03 12:00:00+00'::timestamptz")->fetch(PDO::FETCH_NUM));
