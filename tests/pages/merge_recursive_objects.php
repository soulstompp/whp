<?php
// `array_merge_recursive()`: where a string key meets another value, an object (but a closure)
// on either side is taken as `(array)` takes it; where it meets an array already being merged
// into, PHP throws.
class P { public $p = 1; protected $q = 2; private $r = 3; }
function t($f) {
    try {
        $r = $f();
        echo json_encode($r), "\n";
    } catch (\Throwable $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
var_dump(array_merge_recursive(['s' => new P], ['s' => 'h']));
var_dump(array_merge_recursive(['s' => 'h'], ['s' => new P]));
t(fn() => array_merge_recursive(['s' => new P], ['s' => new P]));
t(fn() => array_merge_recursive(['s' => [1]], ['s' => (object) ['x' => 2]]));
t(fn() => array_merge_recursive(['s' => (object) ['x' => 1]], ['s' => [2]]));
t(fn() => array_merge_recursive(['s' => 1], ['s' => (object) ['x' => 2, 'y' => [3]]]));
t(fn() => array_merge_recursive(['s' => ['t' => 1]], ['s' => ['t' => (object) ['u' => 2]]]));
t(fn() => array_merge_recursive(['s' => (object) []], ['s' => 'h'], ['s' => 'i']));
t(fn() => array_merge_recursive(['s' => new P], ['t' => new P]));
t(fn() => count(array_merge_recursive(['s' => function () {}], ['s' => 1])['s']));
$d = [];
$d['k'] = &$d;
t(fn() => count(array_merge_recursive($d, ['k' => 5])));
t(fn() => count(array_merge_recursive($d, ['k' => ['j' => 1]])));
t(fn() => array_merge_recursive($d, ['k' => ['k' => 1]]));
t(fn() => array_merge_recursive($d, ['k' => (object) ['k' => 1]]));
$e = ['k' => [1]];
$e['k']['k'] = &$e['k'];
t(fn() => array_merge_recursive($e, ['k' => ['k' => 1]]));
t(fn() => array_merge_recursive($e, $e));
t(fn() => count(array_merge_recursive($e, ['k' => ['j' => 1]])));
t(fn() => count(array_merge_recursive(['k' => ['k' => [0]]], $e)));
$r = [[], [], []];
for ($i = 0; $i < 3; $i++) {
    $r[$i]['k'] = &$r[($i + 1) % 3];
}
t(fn() => count(array_merge_recursive($r[0], ['k' => ['k' => ['k' => 1]]])));
t(fn() => array_merge_recursive($r[0], ['k' => ['k' => ['k' => ['k' => 1]]]]));
$src = (object) ['k' => 1];
for ($i = 1; $i < 3; $i++) {
    $src = (object) ['k' => $src];
}
t(fn() => array_merge_recursive($r[0], ['k' => $src]));
t(fn() => array_merge_recursive(['k' => ['a']], ['k' => (object) ['b']]));
