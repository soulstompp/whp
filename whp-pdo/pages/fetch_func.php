<?php
// PDO::FETCH_FUNC: fetchAll calls the callable for each row, its columns as the arguments, and
// gives back what each call returned, in order.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, n int, s text)");
$p->exec("insert into t values (1, 10, 'one'), (2, 20, 'two'), (3, 20, 'three')");
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
function pair($id, $s) { return "$id=$s"; }
d('a function by name', $p->query('select id, s from t')->fetchAll(PDO::FETCH_FUNC, 'pair'));
d('a closure', $p->query('select id, n, s from t')->fetchAll(PDO::FETCH_FUNC, function ($id, $n, $s) { return [$s => $n * $id]; }));
d('an arrow function', $p->query('select n from t')->fetchAll(PDO::FETCH_FUNC, fn($n) => $n + 1));
$k = 100; d('what it takes', $p->query('select n from t')->fetchAll(PDO::FETCH_FUNC, fn($n) => $n + $k));
d('a built-in', $p->query('select s from t')->fetchAll(PDO::FETCH_FUNC, 'strtoupper'));
d('a first-class callable', $p->query('select s from t')->fetchAll(PDO::FETCH_FUNC, strlen(...)));
class R { function __construct(public $pre) {} function row($a, $b) { return $this->pre . $a . $b; } static function st($a) { return "st$a"; } function __invoke($a) { return "inv$a"; } }
d('a method', $p->query('select id, s from t')->fetchAll(PDO::FETCH_FUNC, [new R('m:'), 'row']));
d('a static method', $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, 'R::st'));
d('an object', $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, new R('')));
d('it prints', $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, function ($id) { echo "row $id\n"; return $id; }));
d('fewer columns than parameters', $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, fn($a, $b = 'B') => "$a$b"));
d('more columns than parameters', $p->query('select id, n, s from t')->fetchAll(PDO::FETCH_FUNC, fn($a) => func_num_args() . $a));
d('no rows', $p->query('select id from t where 0')->fetchAll(PDO::FETCH_FUNC, 'pair'));
d('nulls', $p->query('select null, 1.5')->fetchAll(PDO::FETCH_FUNC, fn($a, $b) => var_export([$a, $b], true)));
$n = 0; $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, function ($id) use (&$n) { $n += $id; }); d('by reference', $n);
try { $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, function ($id) { throw new RuntimeException("at $id"); }); } catch (RuntimeException $t) { e('it throws', $t); }
try { $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC); } catch (Throwable $t) { e('no callable', $t); }
try { $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, 'nope'); } catch (Throwable $t) { e('not callable', $t); }
try { $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, 5); } catch (Throwable $t) { e('an int', $t); }
try { $p->query('select id from t')->fetchAll(PDO::FETCH_FUNC, 'pair', 1); } catch (Throwable $t) { e('an argument more', $t); }
try { $p->query('select id from t')->fetch(PDO::FETCH_FUNC); } catch (Throwable $t) { e('fetch', $t); }
try { $p->query('select id from t')->setFetchMode(PDO::FETCH_FUNC, 'pair'); } catch (Throwable $t) { e('setFetchMode', $t); }
$s = $p->query('select id, s from t'); $s->fetch(); d('after one fetch', $s->fetchAll(PDO::FETCH_FUNC, 'pair'));
d('grouped', $p->query('select n, id, s from t')->fetchAll(PDO::FETCH_FUNC | PDO::FETCH_GROUP, fn($id, $s) => "$id:$s"));
d('unique', $p->query('select n, id from t')->fetchAll(PDO::FETCH_FUNC | PDO::FETCH_UNIQUE, fn($id) => $id * 2));
