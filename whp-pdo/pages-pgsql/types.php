<?php
// Each type as a PHP value: numbers, booleans and text, by var_dump under the default attributes
// and under ATTR_STRINGIFY_FETCHES, the server's own text beside each.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$s = new PDO($dsn, null, null, [PDO::ATTR_STRINGIFY_FETCHES => true]);
function show($p, $s, $expr) {
    echo "== $expr\n";
    try {
        $row = $p->query("select $expr as v, ($expr)::text as t")->fetch(PDO::FETCH_NUM);
        echo 'server text: ', var_export($row[1], true), "\n";
        echo 'default:     '; var_dump($row[0]);
        if (!str_contains($expr, 'NaN')) { echo 'stringify:   '; var_dump($s->query("select $expr as v")->fetchColumn()); }
    } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
}
foreach ([
    "(-32768)::smallint", "32767::smallint", "(-2147483648)::integer", "2147483647::integer",
    "(-9223372036854775808)::bigint", "9223372036854775807::bigint", "0::bigint",
    "1.50::numeric", "1::numeric(10,3)", "0::numeric", "(-0.0)::numeric", "1e-20::numeric", "1e20::numeric",
    "'123456789012345678901234567890.123456789012345678901234567890'::numeric", "(2::numeric ^ 200)", "'NaN'::numeric", "'Infinity'::numeric",
    "1.5::real", "0.1::real", "3.4e38::real", "1e-45::real", "16777217::real", "'NaN'::real", "'Infinity'::real", "'-Infinity'::real", "'-0'::real", "(1::real / 3)",
    "0.1::double precision", "1e308::double precision", "5e-324::double precision", "2.2250738585072014e-308::double precision",
    "'NaN'::double precision", "'Infinity'::double precision", "'-Infinity'::double precision", "'-0'::double precision",
    "(0.1::float8 + 0.2::float8)", "1e15::float8", "1e16::float8", "123456789012345680::float8", "9007199254740993::float8",
    "(1::float8 / 3)", "100::float8", "1e-5::float8", "1.5e-7::float8", "0.000123::float8",
    "true", "false", "'t'::boolean",
    "'é'::text", "''::text", "E'a\\nb\\tc'::text", "'ab'::varchar(3)", "'ab'::char(5)", "'abcdef'::char(3)", "'a'::\"char\"", "'nm'::name",
    "'12'::text", "'1.5'::varchar",
] as $e) show($p, $s, $e);
echo "== a table's columns, fetched whole\n";
$p->exec("create temp table n (a smallint, b int, c bigint, d numeric(6,2), e real, f float8, g boolean, h text, i varchar(4), j char(4))");
$p->exec("insert into n values (1, 2, 3, 4.5, 5.5, 6.5, true, 'h', 'i', 'j')");
var_dump($p->query('select * from n')->fetch(PDO::FETCH_ASSOC));
var_dump($s->query("select 1::int2, 2::int4, 3::int8, 4.5::numeric, 5.5::float4, 6.5::float8, true, 'h'::text")->fetch(PDO::FETCH_NUM));
echo "== the session's extra_float_digits, which decides the text a float is read from\n";
foreach ([1, 0, -3] as $x) {
    $p->exec("set extra_float_digits = $x");
    echo "extra_float_digits $x: "; var_dump($p->query('select 0.1::float8 + 0.2::float8, 0.1::real, 1e15::float8 + 0.3')->fetch(PDO::FETCH_NUM));
}
$p->exec('set extra_float_digits = 1');
