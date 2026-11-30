<?php
// The values PDO gives for PostgreSQL's text, integer, bigint and boolean, and NULL of any type,
// under each fetch mode.
$p = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo', 'kenny');
$row = "select 'abc' as t, '' as e, 'é ü 日本' as u, 1 as i, -2147483648 as i4, 2147483647 as big4,
        9223372036854775807 as b, -9223372036854775807 - 1 as bmin, 0::bigint as z,
        true as yes, false as no, null as n, null::numeric as nn, null::int as ni,
        null::timestamptz as nt, 5 = 5 as cmp, length('日本') as l, 'a' || 'b' as cat";
var_dump($p->query($row)->fetch(PDO::FETCH_ASSOC));
var_dump($p->query("select 1 as a, 'x' as b, true as c, null as d")->fetch(PDO::FETCH_NUM));
var_dump($p->query("select 1 as a, 'x' as b, true as c, null as d")->fetch(PDO::FETCH_BOTH));
var_dump($p->query("select 1 as a, 'x' as b, true as c, null as d")->fetch(PDO::FETCH_OBJ));
var_dump($p->query("select 1 as a, 2 as a, 3 as \"A\"")->fetch());
var_dump($p->query("select 1 as \"Mixed Case\", 2")->fetch(PDO::FETCH_ASSOC));
var_dump($p->query('select g as n, g % 2 = 0 as even, g::text as t from generate_series(1, 4) g')->fetchAll(PDO::FETCH_ASSOC));
var_dump($p->query('select g from generate_series(1, 3) g')->fetchAll(PDO::FETCH_COLUMN));
var_dump($p->query("select 'only'")->fetchColumn());
var_dump($p->query('select 1 where false')->fetch());
var_dump($p->query('select 1 where false')->fetchAll());
class Row { public $a; public $b; }
var_dump($p->query("select 7 as a, 'seven' as b")->fetchObject('Row'));
var_dump($p->query("select 7 as a, 'seven' as b")->fetchAll(PDO::FETCH_CLASS, 'Row'));
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_NUM] as $mode) {
    $s = $p->query("select 'k' as key, 10 as v union all select 'l', 20 order by 1", $mode);
    var_dump($s->fetchAll());
}
echo "done\n";
