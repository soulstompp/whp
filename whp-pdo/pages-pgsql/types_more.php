<?php
// Each other type as a PHP value: json, jsonb, arrays, uuid, inet, cidr, money, oid, an enum, a
// domain, a point, a bit string and NULL of each, by var_dump under the default attributes and under
// ATTR_STRINGIFY_FETCHES.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$s = new PDO($dsn, null, null, [PDO::ATTR_STRINGIFY_FETCHES => true]);
$p->exec('drop schema if exists ptypes cascade');
$p->exec('create schema ptypes');
$p->exec("create type ptypes.mood as enum ('sad', 'ok', 'happy')");
$p->exec('create domain ptypes.posint as integer check (value > 0)');
$p->exec('create domain ptypes.word as text');
$p->exec('create type ptypes.pair as (a int, b text)');
function show($p, $s, $expr) {
    echo "== $expr\n";
    try {
        echo 'default:     '; var_dump($p->query("select $expr as v")->fetchColumn());
        echo 'stringify:   '; var_dump($s->query("select $expr as v")->fetchColumn());
    } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
}
foreach (["'{\"a\": 1, \"b\": [1, 2.50]}'::json", "'{\"b\": 2, \"a\": 1, \"c\": 2.50}'::jsonb", "'null'::jsonb", "'\"x\"'::json",
    "'{1,2,3}'::int[]", "'{a,\"b c\",\"d,e\",\"\\\"\",NULL}'::text[]", "'{{1,2},{3,4}}'::int[]", "array[1, null, 3]", "'{}'::int[]",
    "'{1.5,2.5}'::float8[]", "'{t,f}'::bool[]", "'[2:3]={7,8}'::int[]",
    "'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11'::uuid", "'192.168.0.1'::inet", "'192.168.0.1/24'::inet", "'::1'::inet", "'10.0.0.0/8'::cidr",
    "'1.50'::money", "'-1234567.891'::money", "12345::oid", "4294967295::oid", "'ok'::ptypes.mood", "5::ptypes.posint", "'hi'::ptypes.word",
    "'(1,2)'::point", "B'101'", "array['ok', 'sad']::ptypes.mood[]", "'{1.5,NaN}'::numeric[]", "array['1 day'::interval]", "array['2026-11-28 12:00+00'::timestamptz]", "'{\"a b\",c}'::varchar[]", 
    "null", "null::int", "null::bigint", "null::numeric", "null::float8", "null::boolean", "null::text", "null::bytea", "null::json",
    "null::jsonb", "null::int[]", "null::date", "null::timestamptz", "null::interval", "null::uuid", "null::inet", "null::money",
    "null::oid", "null::ptypes.mood", "null::ptypes.posint", "null::ptypes.pair"] as $e) show($p, $s, $e);
$p->exec('drop schema ptypes cascade');
