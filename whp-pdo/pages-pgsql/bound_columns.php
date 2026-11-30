<?php
// Columns bound to variables, a statement's parameters as debugDumpParams() shows them before and
// after it runs, a statement iterated, and getColumnMeta() past the last column.
$p = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny');
$s = $p->prepare('select 1 as a, \'x\' as b, 2.5::float8 as c, true as d, null::int as e');
$s->execute();
$s->bindColumn(1, $a); $s->bindColumn('b', $b); $s->bindColumn(3, $c, PDO::PARAM_STR); $s->bindColumn(4, $d, PDO::PARAM_INT); $s->bindColumn(5, $e);
var_dump($s->fetch(PDO::FETCH_BOUND), $a, $b, $c, $d, $e);
try { $s = $p->prepare('select :a::text as a, :b::int + 1 as b, ? is null'); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
$s = $p->prepare('select :a::text as a, :b::int + 1 as b, :a as c');
$s->bindValue(':a', "it's"); $s->bindValue(':b', 5, PDO::PARAM_INT);
$s->debugDumpParams();
$s->execute(); $s->debugDumpParams();
var_dump($s->fetch(PDO::FETCH_ASSOC));
$s = $p->prepare('select ?::text, ?::int');
$s->bindValue(2, 7, PDO::PARAM_INT); $s->bindValue(1, 'x');
$s->execute(); $s->debugDumpParams(); var_dump($s->fetch(PDO::FETCH_NUM));
foreach ($p->query('select g, g * 2 as d from generate_series(1, 3) g') as $row) { echo $row['g'], ' ', $row['d'], "\n"; }
$st = $p->query('select 1 as one'); var_dump($st->getColumnMeta(0), $st->getColumnMeta(1), $st->columnCount());
