<?php
// Wave 10c: sorts and array_unique over objects, ordered as PHP's comparison orders them, beside the
// arrays of arrays the same comparison orders.
class O { public $k; public $t; function __construct($k, $t) { $this->k = $k; $this->t = $t; } }
function txt($v) { if (is_object($v) || is_array($v)) { $p = []; foreach ((array) $v as $k => $w) { $p[] = "$k:" . txt($w); } return (is_object($v) ? "{" : "[") . implode(",", $p) . (is_object($v) ? "}" : "]"); } return var_export($v, true); }
function show($a) { foreach ($a as $key => $v) { echo $key, "=", txt($v), " "; } echo "\n"; }
$a = [new O(2, 'a'), new O(1, 'b'), new O(2, 'c'), new O(1, 'a'), new O(3, 'z'), new O(1, 'b')];
$b = $a; sort($b); show($b);
$b = $a; rsort($b); show($b);
$b = $a; asort($b); show($b);
$b = $a; arsort($b); show($b);
$b = ['x' => $a[0], 'y' => $a[1], 'z' => $a[0]]; asort($b); show($b); arsort($b); show($b);
$s = [(object)['k' => 2], (object)['k' => 1], (object)['k' => 2, 'x' => 0], (object)['k' => 0], (object)[], (object)['k' => 1, 'x' => -1]];
$b = $s; sort($b); show($b); rsort($b); show($b);
$e = [new O([1, 2], 'x'), new O([1], 'y'), new O([0, 5], 'z'), new O([], 'w'), new O([0, 5], 'a')]; $b = $e; sort($b); show($b);
$f = [new O(1.5, 2), new O(-3, 2.0), new O(1.5, 1), new O(2, 0)]; $b = $f; sort($b); show($b);
$g = [new O('b', 'x'), new O('a', 'y'), new O('b', 'a')]; $b = $g; sort($b); show($b);
$h = [new O(true, 1), new O(false, 2), new O(true, 0)]; $b = $h; sort($b); show($b);
$n = [new O(new O(2, 1), 0), new O(new O(1, 9), 1), new O(new O(2, 0), 2)]; $b = $n; sort($b); show($b);
$m = [[3, 'a'], [1, 'b'], [3, 'A'], [2], [1, 'a']]; $b = $m; sort($b); show($b); rsort($b); show($b);
$k = [['x' => 2, 'y' => 1], ['x' => 1, 'y' => 5], ['x' => 1, 'y' => 2]]; $b = $k; asort($b); show($b);
$u = new O(1, 1); show(array_unique([$u, $u, new O(1, 1), new O(0, 1), new O(1, 1.0)], SORT_REGULAR));
show(array_unique([[1, 2], [1, 2], [2, 1], [1], [1.0]], SORT_REGULAR));
$one = [new O(1, 2)]; sort($one); show($one);
$same = [$u, $u]; sort($same); show($same);
echo "-- obj_objarr's\n";
class Q { public $list = []; public $map = ['a' => 1]; }
$sorted = [(object) ['k' => 2], (object) ['k' => 1]]; sort($sorted); echo $sorted[0]->k, "\n";
$v = new Q; $arr2 = [$v, $v, new Q]; echo count(array_unique($arr2, SORT_REGULAR)), "\n";
$byname = array_combine(['x', 'y'], [new Q, new Q]); $byname['x']->list[] = 1; echo count($byname['x']->list), count($byname['y']->list), "\n";
$a = [['b' => 1, 'a' => 2], ['b' => 0, 'a' => 3], ['b' => 1, 'a' => 1], ['b' => 1]];
sort($a); echo json_encode($a), "\n"; rsort($a); echo json_encode($a), "\n";
$c = [[1, 'x' => 2], [1, 'x' => 1], [0, 'x' => 9], [2]]; asort($c); echo json_encode($c), "\n"; arsort($c); echo json_encode($c), "\n";
$d = [[[2], 1], [[1], 2], [[1, 0], 0], [[], 5]]; sort($d); echo json_encode($d), "\n";
