<?php
// PDO::ATTR_DEFAULT_FETCH_MODE: what setAttribute() takes and keeps of it (in 16 bits), the
// statement taking the connection's default as it is made, and a default checked only as a
// fetch uses it, as that fetch checks a mode it is given; fetchObject() and fetchColumn() pass
// it over.
$p = new PDO('sqlite::memory:');
function d($label, $v) { echo "-- $label\n"; var_dump($v); }
function e($label, Throwable $t) { echo "-- $label\n", get_class($t), ': ', $t->getMessage(), "\n"; }
foreach (['2', ' 3', '3 ', '+3', true, [3], 65536, 70000, -2, 2 ** 40, PHP_INT_MAX, 99, 1024] as $v) {
    $label = var_export($v, true);
    try { d("set $label", [$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, $v), $p->getAttribute(PDO::ATTR_DEFAULT_FETCH_MODE)]); }
    catch (Throwable $t) { e("set $label", $t); }
}
foreach (['2.5', 2.5, 7.0, null, '', 'x', '0x2', false, [], 0] as $v) {
    try { $p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, $v); echo "taken\n"; } catch (Throwable $t) { e('set ' . var_export($v, true), $t); }
}
d('kept', $p->getAttribute(PDO::ATTR_DEFAULT_FETCH_MODE));
$q = "select 'stdClass' as a, 'y' as b";
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_OBJ, PDO::FETCH_BOUND, PDO::FETCH_COLUMN, PDO::FETCH_NAMED,
          PDO::FETCH_CLASS, PDO::FETCH_INTO, PDO::FETCH_CLASS | PDO::FETCH_CLASSTYPE, PDO::FETCH_GROUP | PDO::FETCH_COLUMN,
          PDO::FETCH_GROUP | PDO::FETCH_UNIQUE | PDO::FETCH_NUM, PDO::FETCH_SERIALIZE, PDO::FETCH_PROPS_LATE, -1, 1024] as $m) {
    $p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, $m);
    echo "== $m as ", $p->getAttribute(PDO::ATTR_DEFAULT_FETCH_MODE), "\n";
    try { d('fetch', $p->query($q)->fetch()); } catch (Throwable $t) { e('fetch', $t); }
    try { d('fetchAll', $p->query($q)->fetchAll()); } catch (Throwable $t) { e('fetchAll', $t); }
    try { $s = $p->prepare($q); $s->execute(); d('prepared', $s->fetch()); } catch (Throwable $t) { e('prepared', $t); }
    d('fetchObject', $p->query($q)->fetchObject());
    d('fetchColumn', $p->query($q)->fetchColumn(1));
}
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
$s = $p->prepare('select 1 as a');
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_NUM);
$s->execute();
d('as the statement was made', $s->fetch());
$s = $p->query('select 1 as a');
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_ASSOC);
d('as the query was made', $s->fetch());
$s = $p->query('select 1 as a');
$s->setFetchMode(PDO::FETCH_NUM);
$s->setFetchMode(PDO::FETCH_DEFAULT);
$p->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_BOTH);
d('setFetchMode(FETCH_DEFAULT) as it was set', $s->fetch());
$q = new PDO('sqlite::memory:', null, null, [PDO::ATTR_DEFAULT_FETCH_MODE => '5']);
d('an option', [$q->getAttribute(PDO::ATTR_DEFAULT_FETCH_MODE), $q->query('select 1 as one')->fetch()]);
try { new PDO('sqlite::memory:', null, null, [PDO::ATTR_DEFAULT_FETCH_MODE => 0]); } catch (Throwable $t) { e('an option of 0', $t); }
try { new PDO('sqlite::memory:', null, null, [PDO::ATTR_DEFAULT_FETCH_MODE => 'x']); } catch (Throwable $t) { e('an option of a string', $t); }
