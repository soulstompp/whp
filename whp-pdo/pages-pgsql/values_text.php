<?php
// What a value becomes on its way out of PostgreSQL: the server's own arithmetic and text, and PHP's
// types; and PHP's values going in through execute(), each sent as text with no type.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
foreach (['0.1 + 0.2', '1.0 / 3', '1e308::float8 * 10', '-1e308::float8 * 10', '9223372036854775807', '9223372036854775807 + 1',
          '-9223372036854775808', '2 / 3', '7 % 3', "'12' + 1", "'1e3' + 0", "'abc' + 1", '100000000000000000000', '1.0', '1e15', '1e16',
          '123456789012345678', '0.1', "to_char(0.1, '0.99999999999999999999')", "1e100::float8::text", "(0.1::float8)::numeric(30,20)", "round(2.5)", "round(-2.5)", "round(1.005, 2)",
          "round(2.5::float8)", "cast(1.9 as int)", "cast('x' as real)", "upper('é')", "lower('ÉA')", "length('é')", "length('\\x00ff'::bytea)", "encode('é'::bytea, 'hex')", "'a' || null",
          "pg_typeof(1.0)", "sqrt(2)", "pow(2, 0.5)", "pi()", "1/0", "1.0/0", "'\\x000000'::bytea::text", "json_build_object('a', 1.5, 'b', null)",
          "date '2026-11-26' + interval '1 month'", "to_char(date '2026-11-26', 'DDD')", "random() = random()", "'A' = 'a'", "'A' like 'a'", "strpos('héllo', 'l')",
          "substr('héllo', 2, 2)", "quote_literal(0.1)", "quote_literal('\\x00'::bytea)", "1e-7", "-0.0", "-0.0::float8", "0.0 = -0.0", "(0.1 + 0.2)::text", "1.5::text", "100.0::text", "1e15 + 0.3",
          "(0.1::float8 + 0.2::float8)::text", "(2.0 / 3)::text", "'NaN'::float8", "'Infinity'::float8", "'-Infinity'::numeric", "'NaN'::numeric"] as $e) {
    try { $s = $p->prepare("select $e"); $s->execute(); $v = $s->fetchColumn(); echo str_pad($e, 34), ' '; var_dump($v); }
    catch (Throwable $t) { echo str_pad($e, 34), ' ', get_class($t), ': ', $t->getMessage(), "\n"; }
}
echo "-- PHP values going in through execute\n";
foreach ([PHP_INT_MAX, PHP_INT_MIN, 0.1, 1e100, -0.0, 1.0, 1.5e-7, true, false, null, "0x1A", "007", "", " 12 "] as $v) {
    try {
        $s = $p->prepare('select ?, ?::text, pg_typeof(?::text)');
        $s->execute([$v, $v, $v]);
        $shown = [];
        foreach ($s->fetch(PDO::FETCH_NUM) as $x) { $shown[] = var_export($x, true); }
        echo str_pad(var_export($v, true), 30), ' ', implode(' | ', $shown), "\n";
    } catch (Throwable $t) { echo str_pad(var_export($v, true), 30), ' ', get_class($t), ': ', $t->getMessage(), "\n"; }
}
