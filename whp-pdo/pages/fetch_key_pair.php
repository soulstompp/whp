<?php
// PDO::FETCH_KEY_PAIR: a result of two columns as one array, the first column's values its keys
// (an int as itself, anything else by its text, a string of an int's own digits as that int),
// the last row of a key at the place of its first; any other number of columns PDO's error.
$p = new PDO('sqlite::memory:');
$p->exec("create table t (id integer primary key, n int, s text)");
$p->exec("insert into t values (1, 10, 'one'), (2, 20, 'two'), (3, 20, 'three')");
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
d('text keys', $p->query('select s, n from t')->fetchAll(PDO::FETCH_KEY_PAIR));
d('a key twice', $p->query('select n, s from t')->fetchAll(PDO::FETCH_KEY_PAIR));
d('null, real and blob keys', $p->query("select null, 1 union all select 1.5, 2 union all select x'41', 3")->fetchAll(PDO::FETCH_KEY_PAIR));
d('reals', $p->query('select 2.0, 1 union all select -0.0, 2 union all select 1e20, 3 union all select 9e999, 4 union all select 0.1 + 0.2, 5 union all select 2.7, 6')->fetchAll(PDO::FETCH_KEY_PAIR));
d('strings of digits', $p->query("select '7', 1 union all select '07', 2 union all select '-0', 3 union all select '-7', 4")->fetchAll(PDO::FETCH_KEY_PAIR));
d('the int range', $p->query("select 9223372036854775807, 1 union all select '9223372036854775808', 2")->fetchAll(PDO::FETCH_KEY_PAIR));
try { $p->query('select n, s, id from t')->fetchAll(PDO::FETCH_KEY_PAIR); } catch (PDOException $t) { e('three columns', $t); var_dump($t->errorInfo, $t->getCode()); }
try { $p->query('select n from t')->fetchAll(PDO::FETCH_KEY_PAIR); } catch (PDOException $t) { e('one column', $t); }
d('three columns, no rows', $p->query('select n, s, id from t where 0')->fetchAll(PDO::FETCH_KEY_PAIR));
d('no rows', $p->query('select n, s from t where 0')->fetchAll(PDO::FETCH_KEY_PAIR));
try { $p->query('select n, s from t')->fetchAll(PDO::FETCH_KEY_PAIR, 1); } catch (Throwable $t) { e('an argument', $t); }
$s = $p->query('select n, s from t');
d('setFetchMode', $s->setFetchMode(PDO::FETCH_KEY_PAIR));
d('fetchAll in it', $s->fetchAll());
$s = $p->query('select n, s from t', PDO::FETCH_KEY_PAIR);
d('query in it', $s->fetchAll());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_KEY_PAIR);
d('default', $p->query('select n, s from t')->fetchAll());
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
d('stringified', $p->query('select n, id from t')->fetchAll(PDO::FETCH_KEY_PAIR));
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_TO_STRING);
d('nulls as strings', $p->query('select null, null')->fetchAll(PDO::FETCH_KEY_PAIR));
$p->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);
$s = $p->query('select n, s from t');
$s->fetch();
d('after one fetch', $s->fetchAll(PDO::FETCH_KEY_PAIR));
