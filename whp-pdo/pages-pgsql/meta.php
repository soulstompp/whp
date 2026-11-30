<?php
// getColumnMeta for each type: native_type, pgsql:oid, pgsql:table_oid, table, len, precision,
// pdo_type, flags; oids the server makes fresh each run are named by what they are.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$p->exec('drop schema if exists pmeta cascade');
$p->exec('create schema pmeta');
$p->exec("create type pmeta.mood as enum ('sad', 'ok')");
$p->exec('create domain pmeta.posint as integer check (value > 0)');
$p->exec('create type pmeta.pair as (a int, b text)');
$p->exec("create table pmeta.t (i2 smallint, i4 integer not null, i8 bigint primary key, nu numeric, n62 numeric(6,2), r real, d double precision,
    b boolean, tx text, vc varchar(10), ch char(5), by bytea, js json, jb jsonb, ai int[], at text[], dt date, tm time, tz timetz,
    ts timestamp(3), tt timestamptz, iv interval, uu uuid, ine inet, ci cidr, mo money, oi oid, mood pmeta.mood, pos pmeta.posint, pr pmeta.pair)");
$p->exec("insert into pmeta.t values (1, 2, 3, 4, 5.5, 6.5, 7.5, true, 'tx', 'vc', 'ch', null, '{}', '{}', '{1}', '{a}', '2026-11-28', '12:00',
    '12:00+00', '2026-11-28 12:00', '2026-11-28 12:00+00', '1 day', 'a0eebc99-9c0b-4ef8-bb6d-6bb9bd380a11', '127.0.0.1', '10.0.0.0/8', 1, 1, 'ok', 5, null)");
$names = [];
foreach ($p->query("select 'pmeta.t'::regclass::oid as o, 'pmeta.t' as n union all select oid, 'type ' || typname from pg_type where typnamespace = 'pmeta'::regnamespace") as $r) {
    $names[$r['o']] = "<oid of {$r['n']}>";
}
function meta($p, $sql, $names) {
    echo "== $sql\n";
    $s = $p->query($sql);
    for ($i = 0; $i < $s->columnCount(); $i++) {
        $m = $s->getColumnMeta($i);
        foreach (['pgsql:oid', 'pgsql:table_oid'] as $k) if (isset($m[$k]) && isset($names[$m[$k]])) $m[$k] = $names[$m[$k]];
        echo '  ', json_encode($m, JSON_UNESCAPED_SLASHES), "\n";
    }
}
meta($p, 'select * from pmeta.t', $names);
meta($p, "select 1 as a, 1::int8 as b, 'x' as c, null as d, i4 + 1 as f, i4 as \"Mixed\", t.i2 from pmeta.t t", $names);
meta($p, 'select x.i4, y.i4 from pmeta.t x, pmeta.t y', $names);
echo "-- column keys present, and its other uses\n";
$s = $p->query('select i4 from pmeta.t');
var_dump(array_keys($s->getColumnMeta(0)), $s->getColumnMeta(1), $s->getColumnMeta(99));
try { var_dump($s->getColumnMeta(-1)); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
$s = $p->prepare('select i4 from pmeta.t where i4 = ?');
try { var_dump($s->getColumnMeta(0)); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
$s->execute([2]);
var_dump($s->getColumnMeta(0)['native_type'] ?? null);
$s = $p->query('select * from pmeta.t where false');
var_dump($s->getColumnMeta(0)['native_type'] ?? null);
$p->exec('drop schema pmeta cascade');
