<?php
// Placeholders: ? and :name as the server receives them (current_query()), inside literals, quoted
// names, comments and dollar quotes, beside :: casts and the jsonb ? operators; the statement's
// name in the server's text, and the statements the server holds.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
function run($p, $sql, $values = []) {
    echo "-- ", var_export($sql, true), ' ', implode('', explode("\n", var_export($values, true))), "\n";
    try {
        $s = $p->prepare($sql);
        $s->execute($values);
        $r = $s->fetch(PDO::FETCH_NUM);
        echo '   server got: ', var_export($r[0], true), "\n   rest: ", var_export(array_slice($r, 1), true), "\n";
    } catch (Throwable $t) { echo '   ', get_class($t), ': ', $t->getMessage(), "\n"; }
}
function held($p) { return $p->query('select count(*) from pg_prepared_statements')->fetchColumn(); }
$cases = [
    ['select current_query(), ?, ?', ['a', 'b']],
    ['select current_query(), :x, :y', ['x' => 'a', 'y' => 'b']],
    ['select current_query(), :x::int + 1, :y::text', ['x' => '41', 'y' => 'b']],
    ['select current_query(), :x, :x', ['x' => 'same']],
    ['select current_query(), :x || :y || :x', ['x' => 'A', 'y' => 'B']],
    ["select current_query(), '?', ':x', ?", ['v']],
    ["select current_query(), 'it''s ? :x', ?", ['v']],
    ["select current_query(), E'it\\'s ? :x', ?", ['v']],
    ["select current_query(), 1 as \"?\", 2 as \":x\", ?", ['v']],
    ["select current_query(), 1 as \"a\"\"?\", ?", ['v']],
    ["select current_query(), ? -- ? :x\n, 2", ['v']],
    ["select current_query(), ? /* ? :x */, 2", ['v']],
    ["select current_query(), ? /* a /* nested ? */ :x */, 2", ['v']],
    ["select current_query(), \$\$a ? :x\$\$, ?", ['v']],
    ["select current_query(), \$t\$a ? :x \$\$ ?\$t\$, ?", ['v']],
    ["select current_query(), '{\"a\": 1}'::jsonb ?? 'a'", []],
    ["select current_query(), '{\"a\": 1}'::jsonb ??| array['a', 'b'], '{\"a\": 1}'::jsonb ??& array['a', 'b']", []],
    ["select current_query(), '{\"a\": 1}'::jsonb ? 'a'", []],
    ["select current_query(), '{\"a\": 1}'::jsonb ? ?", ['a']],
    ["select current_query(), ?? , ?", ['v']],
    ["select current_query(), '??', ?", ['v']],
    ['select current_query(), :a1, :a_b, :_c', ['a1' => 1, 'a_b' => 2, '_c' => 3]],
    ['select current_query(), :Ab, :ab', ['Ab' => 'upper', 'ab' => 'lower']],
    ['select current_query(), :1', ['1' => 'v']],
    ['select current_query(), $1', ['v']],
    ['select current_query(), $1, ?', ['v', 'w']],
    ['select current_query(), ?1', ['v']],
    ['select current_query(), :x:y', ['x' => 'v']],
    ['select current_query(), ::text', []],
    ['select current_query(), ?, :x', ['v', 'x' => 'w']],
    ['select current_query(), ?::text[]', ['{a,b}']],
    ["select current_query(), array[?, ?]", ['a', 'b']],
];
$p = new PDO($dsn);
foreach ($cases as [$sql, $values]) run($p, $sql, $values);
foreach ([['select current_query(), 1 as x:y', ['y' => 'v']], ['select current_query(), :x:y', ['x' => 'a', 'y' => 'b']],
          ['select current_query(), (:x):y', ['x' => 'a', 'y' => 'b']], ['select current_query(), :1', [':1' => 'v']],
          ['select current_query(), :1x', [':1x' => 'v']], ['select current_query(), :é', ['é' => 'v']],
          ['select current_query(), 1 as a$b, ?', ['v']], ["select current_query(), 'a\\' || ?", ['v']],
          ['select current_query(), 1 as a?', ['v']], ['select current_query(), ?::text, ?::text', ['a']],
          ['select $1::text', []], ['select $1::text', ['a', 'b']], ['select $2::text', ['a']], ['select $1::text', ['a' => 'x']],
          ['select current_query(), ? /* ?', ['v']], ["select current_query(), ? || 'abc", ['v']]] as [$sql, $values]) run($p, $sql, $values);
echo "-- the names PDO gives its statements, counted for each connection\n";
$r = new PDO($dsn);
for ($i = 1; $i <= 18; $i++) {
    $s = $r->prepare('select ?::int');
    try { $s->execute(); } catch (PDOException $e) { echo $i, ' ', $e->getMessage(), "\n"; }
}
$r->exec('select 1');
$s = $r->prepare('select ?::int');
try { $s->execute(); } catch (PDOException $e) { echo 'after exec: ', $e->getMessage(), "\n"; }
$r->query('select 1');
$s = $r->prepare('select ?::int');
try { $s->execute(); } catch (PDOException $e) { echo 'after query: ', $e->getMessage(), "\n"; }
$s = $r->prepare('select ?::int, ?::int');
try { $s->execute([1]); } catch (PDOException $e) { echo 'one of two: ', $e->getMessage(), "\n"; }
$s->bindValue(2, 5);
try { $s->execute(); } catch (PDOException $e) { echo 'the second bound: ', $e->getMessage(), "\n"; }
$t = new PDO($dsn);
$s = $t->prepare('select ?::int');
try { $s->execute(); } catch (PDOException $e) { echo 'a second connection: ', $e->getMessage(), "\n"; }
echo "-- the statements the server holds\n";
$q = new PDO($dsn);
echo 'before: ', held($q), "\n";
$s = $q->prepare('select ?::int'); echo 'after prepare: ', held($q), "\n";
$s->execute([1]); echo 'after execute: ', held($q), "\n";
$s->execute([2]); echo 'after a second execute: ', held($q), "\n";
unset($s); echo 'after unset: ', held($q), "\n";
