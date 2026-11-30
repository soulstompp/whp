<?php
// Binding: each PARAM_* with each kind of PHP value, read from the server's side: the parameter's
// type as the server declared it (pg_prepared_statements), its text, and what comes back.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
function declared($p, $sql) {
    $r = $p->query("select parameter_types::text from pg_prepared_statements where statement = " . $p->quote($sql))->fetchAll(PDO::FETCH_COLUMN);
    return implode(',', $r);
}
function hx($s) { $o = ''; for ($i = 0; $i < strlen($s); $i++) { $o .= sprintf('%02x', ord($s[$i])); } return $o; }
$values = ['int 7' => 7, 'int max' => PHP_INT_MAX, 'float 0.1+0.2' => 0.1 + 0.2, 'float 1e100' => 1e100,
    'float -0.0' => -0.0, 'float 2.0' => 2.0, 'true' => true, 'false' => false, 'null' => null,
    "string '7'" => '7', "string 'abc'" => 'abc', "string ''" => '', "string 't'" => 't'];
$types = ['(none)' => null, 'PARAM_NULL' => PDO::PARAM_NULL, 'PARAM_BOOL' => PDO::PARAM_BOOL, 'PARAM_INT' => PDO::PARAM_INT,
    'PARAM_STR' => PDO::PARAM_STR, 'PARAM_LOB' => PDO::PARAM_LOB, 'PARAM_STR|NATL' => PDO::PARAM_STR | PDO::PARAM_STR_NATL,
    'PARAM_STR_CHAR' => PDO::PARAM_STR_CHAR, 'PARAM_STMT' => PDO::PARAM_STMT, '99' => 99];
$sql = "select ? as v";
foreach ($types as $tn => $t) {
    echo "#### $tn\n";
    foreach ($values as $vn => $a) {
        echo str_pad($vn, 18), ' ';
        try {
            $s = $p->prepare($sql);
            if ($t === null) { $s->bindValue(1, $a); } else { $s->bindValue(1, $a, $t); }
            $s->execute();
            $r = $s->fetch(PDO::FETCH_NUM);
            echo "declared {", declared($p, "select \$1 as v"), "} back ", var_export($r[0], true), "\n";
        } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    }
}
echo "#### the text sent, by ?::text\n";
foreach ($types as $tn => $t) {
    foreach (['float 0.1+0.2', 'float 1e100', 'float -0.0', 'true', 'false', 'int 7'] as $vn) {
        try {
            $s = $p->prepare('select ?::text');
            if ($t === null) { $s->bindValue(1, $values[$vn]); } else { $s->bindValue(1, $values[$vn], $t); }
            $s->execute();
            echo str_pad($tn, 16), str_pad($vn, 16), var_export($s->fetchColumn(), true), "\n";
        } catch (Throwable $e) { echo str_pad($tn, 16), str_pad($vn, 16), get_class($e), ': ', $e->getMessage(), "\n"; }
    }
}
echo "#### each value into a parameter of the type the server gives it\n";
foreach ([['select ?::int + 1', '41'], ['select ?::int + 1', 41], ['select ?::int + 1', ' 12 '], ['select ?::int + 1', '0x1A'],
          ['select ?::int', '99999999999'], ['select ?::int', 1.5], ['select ?::int', 'abc'], ['select ?::bigint', '-9223372036854775808'],
          ['select ?::smallint', '40000'], ['select ?::bool', true], ['select ?::bool', false], ['select ?::bool', 'yes'],
          ['select ?::numeric', '1.50'], ['select ?::numeric', 0.1 + 0.2], ['select ?::numeric', 'x'], ['select ?::float8', '0.3'],
          ['select ?::float8', 1e100], ['select ?::float8', 'NaN'], ['select ?::float8', '1e400'], ['select ?::real', '0.1'],
          ['select ?::date', '2026-11-28'], ['select ?::date', '2026-13-45'], ['select ?::date', 'today'] , ['select ?::uuid', 'x'],
          ['select ?::uuid', 'A0EEBC99-9C0B-4EF8-BB6D-6BB9BD380A11'], ['select ?::int[]', '{1,2,3}'], ['select ?::int[]', '{1,x}'],
          ['select ?::jsonb', '{"b": 2, "a": 1}'], ['select ?::jsonb', '{bad'], ['select ?::json', '{bad'], ['select ?::inet', '10.0.0.1'],
          ['select ?::interval', '1 day 2 hours'], ['select ?::time', '25:00'], ['select ?::text', "a\0b"], ['select ?::int', "\xff"],
          ['select ?::text', "\xff"], ['select ?::varchar(2)', 'abc'], ['select ?::char(2)', 'abc'], ['select ?::name', 'nm'],
          ['select ?::int, ?::date', 'x'], ['select length(?)', 'abc'], ['select ? || ?', 'a']] as [$q, $v]) {
    try {
        $s = $p->prepare($q);
        $s->execute(str_contains($q, '?, ?') || str_contains($q, '? || ?') ? [$v, $v] : [$v]);
        echo str_pad($q . ' ' . var_export($v, true), 46), var_export($s->fetch(PDO::FETCH_NUM), true), "\n";
    } catch (PDOException $e) { echo str_pad($q . ' ' . var_export($v, true), 46), $e->getMessage(), "\n"; var_dump($e->errorInfo); }
}
echo "#### execute([...]) declares nothing\n";
$s = $p->prepare('select ? as a, ? as b, ? as c, ? as d');
$s->execute([1, 1.5, true, null]);
var_dump($s->fetch(PDO::FETCH_NUM), declared($p, 'select $1 as a, $2 as b, $3 as c, $4 as d'));
echo "#### PARAM_LOB into bytea and text columns\n";
$p->exec('create temp table l (b bytea, t text)');
$s = $p->prepare('insert into l values (?, ?)');
$s->bindValue(1, "a\0b", PDO::PARAM_LOB); $s->bindValue(2, 'plain', PDO::PARAM_LOB); $s->execute();
try { $s->bindValue(1, "a\0b", PDO::PARAM_STR); $s->bindValue(2, 'x', PDO::PARAM_STR); $s->execute(); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
try { $s->bindValue(1, "a\\000b", PDO::PARAM_STR); $s->bindValue(2, "y\0z", PDO::PARAM_STR); $s->execute(); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
try { $s->bindValue(1, 'z', PDO::PARAM_LOB); $s->bindValue(2, "q\0r", PDO::PARAM_LOB); $s->execute(); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
try { $s = $p->prepare('select ?::int'); $s->bindValue(1, '12', PDO::PARAM_LOB); $s->execute(); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
foreach ($p->query("select encode(b, 'hex'), t from l")->fetchAll(PDO::FETCH_NUM) as $r) echo implode(' | ', $r), "\n";
echo "#### bindParam reads its variable at each execute\n";
$s = $p->prepare('select ?::text as v');
$x = 1; $s->bindParam(1, $x);
$s->execute(); var_dump($s->fetchColumn());
$x = 'two'; $s->execute(); var_dump($s->fetchColumn());
$x = null; $s->execute(); var_dump($s->fetchColumn());
$s = $p->prepare('select ?::int + 1 as v');
$y = 41; $s->bindParam(1, $y, PDO::PARAM_INT | PDO::PARAM_INPUT_OUTPUT);
var_dump($s->execute(), $s->fetchColumn(), $y);
foreach ([[41, PDO::PARAM_INT], [true, PDO::PARAM_BOOL], [7, PDO::PARAM_BOOL], ['ab', PDO::PARAM_LOB], [5, PDO::PARAM_LOB],
          [true, PDO::PARAM_LOB], [true, PDO::PARAM_INT], [false, PDO::PARAM_STMT], [0.5, PDO::PARAM_INT], [5, PDO::PARAM_NULL]] as [$v, $t]) {
    $s = $p->prepare('select ?::text');
    $y = $v; $s->bindParam(1, $y, $t);
    $s->execute(); $first = $s->fetchColumn(); $was = $y;
    $s->execute();
    echo str_pad(var_export($v, true) . " type $t", 20), var_export($first, true), ' ', var_export($was, true), ' ', var_export($y, true), "\n";
}
$s = $p->prepare('select ?::text'); $y = 1.5; $s->bindParam(1, $y, PDO::PARAM_STR, 10); $s->execute(); var_dump($s->fetchColumn(), $y);
$s = $p->prepare('select ?::text'); $y = false; $s->bindParam(1, $y, PDO::PARAM_STR, 3); $s->execute(); var_dump($s->fetchColumn(), $y);
$s = $p->prepare('select :a::text, :b::text');
$s->bindValue(':a', 'A'); $s->bindValue('b', 'B'); $s->execute(); var_dump($s->fetch(PDO::FETCH_NUM));
try { $s->bindValue(0, 'x'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { var_dump($s->bindValue(':nope', 'x')); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; var_dump($e->errorInfo); }
$s2 = $p->prepare('select ?::text');
try { var_dump($s2->bindValue(5, 'x')); $s2->execute(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; var_dump($e->errorInfo); }
try { var_dump($s2->bindValue(':a', 'x')); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$s3 = $p->prepare('select :a::text');
var_dump($s3->bindValue(1, 'by place'), $s3->execute(), $s3->fetchColumn());
try { $s3->bindValue(2, 'x'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $v = 1; $s3->bindParam(':b', $v); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$s3->execute(['x']); var_dump($s3->fetchColumn());
$s3->execute(['a' => 'x', ':a' => 'y']); var_dump($s3->fetchColumn());
$s4 = $p->prepare('select 1');
var_dump($s4->bindValue(1, 'x'));
echo "#### PARAM_INT with values out of reach\n";
foreach (['007', '4.5', 4.5, '9223372036854775808', 'abc', 1e30] as $v) {
    try { $s = $p->prepare("select ? as v"); $s->bindValue(1, $v, PDO::PARAM_INT); $s->execute();
        echo str_pad(var_export($v, true), 24), var_export($s->fetchColumn(), true), " {", declared($p, "select \$1 as v"), "}\n"; }
    catch (Throwable $e) { echo str_pad(var_export($v, true), 24), get_class($e), ': ', $e->getMessage(), "\n"; }
}
echo "#### PARAM_BOOL with strings\n";
foreach (['t', 'f', '0', '1', '', 'yes', 'abc', 2] as $v) {
    try { $s = $p->prepare('select ? as v'); $s->bindValue(1, $v, PDO::PARAM_BOOL); $s->execute();
        echo str_pad(var_export($v, true), 10), var_export($s->fetchColumn(), true), ' {', declared($p, 'select $1 as v'), "}\n"; }
    catch (Throwable $e) { echo str_pad(var_export($v, true), 10), get_class($e), ': ', $e->getMessage(), "\n"; }
}
