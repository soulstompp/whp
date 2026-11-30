<?php
// Wave 10c: chunks, padding and columns.
function e($t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
echo "-- array_chunk\n";
var_dump(array_chunk(['a' => 1, 'b' => 2, 3, 4, 5], 2), array_chunk(['a' => 1, 'b' => 2, 3, 4, 5], 2, true));
var_dump(array_chunk([], 2), array_chunk([1, 2, 3], PHP_INT_MAX), array_chunk([5 => 1], 1, true), array_chunk([1, 2, 3], 1));
try { array_chunk([1], 0); } catch (ValueError $t) { e($t); }
try { array_chunk([1], -3); } catch (ValueError $t) { e($t); }
$x = 1; $r = array_chunk(['a' => &$x, 'b' => [2]], 5); $x = 4; var_dump($r);
echo "-- array_pad\n";
var_dump(array_pad(['a' => 1, 5 => 2], 4, 0), array_pad(['a' => 1, 5 => 2], -4, 0));
var_dump(array_pad([5 => 1, 6 => 2], 1, 0), array_pad([5 => 1, 6 => 2], -2, 0), array_pad([5 => 1, 6 => 2], 3, 'z'), array_pad([], 3, []), array_pad([], 0, 1), array_pad([1], -1, 0));
$o = new stdClass; $p = array_pad([], 3, $o); $p[0]->k = 1; var_dump($p);
foreach ([PHP_INT_MAX, PHP_INT_MIN, 1073741825, -1073741825] as $n) { try { array_pad([1, 2, 3], $n, 0); } catch (ValueError $t) { e($t); } }
var_dump(count(array_pad([1, 2], 1000, 0)), count(array_pad([1, 2], -1000, 0)));
echo "-- array_column\n";
$rows = [['id' => 3, 'n' => 'a', 0 => 'z'], ['id' => '5', 'n' => 'b'], ['n' => 'c'], 7, 'str', null, ['id' => true, 'n' => 'e'], ['id' => '08', 'n' => 'g'], ['id' => -0.0, 'n' => 'h'], ['id' => 2.0, 'n' => 'i']];
var_dump(array_column($rows, 'n'), array_column($rows, 'n', 'id'), array_column($rows, null, 'id'), array_column($rows, 0), array_column($rows, '0'), array_column($rows, 'zz', 'n'));
var_dump(array_column([['a' => 1, 'b' => 2], ['a' => 3]], 'a', 'b'), array_column([['a' => 1, 'b' => 2], ['a' => 3, 'b' => 2]], 'a', 'b'), array_column([['a' => 1, 'b' => false]], 'a', 'b'));
var_dump(array_column(['x' => ['a' => 1], 'y' => ['a' => 2]], 'a'), array_column([1 => ['a' => 1], 'k' => ['a' => 2]], null), array_column([['a' => null], ['a' => [1, 2]]], 'a'), array_column([], 'a'));
try { array_column([['a' => 1, 'b' => new stdClass]], 'a', 'b'); } catch (TypeError $t) { e($t); }
try { array_column([['a' => 1, 'b' => []]], 'a', 'b'); } catch (TypeError $t) { e($t); }
class P { public $a = 1; protected $b = 2; private $c = 3; public $d; public int $u; }
$q = new P; $s = (object) ["a" => 1, "d" => null, "dyn" => 9];
var_dump(array_column([new P, $q], 'a'), array_column([$q, $s], "d"), array_column([$s], "dyn"), array_column([$s, $q], "a", "dyn"), array_column([$q], 'zz'), array_column([$q], 'u'));
var_dump(array_column([(object)['a' => 1, '5' => 2]], '5'), array_column([(object)['a' => 1, '5' => 2]], 5), array_column([new P], null, 'a'));
$x = 1; $r = array_column([['a' => &$x, 'b' => 'k']], 'a', 'b'); $x = 5; var_dump($r);
$x = 1; $r = array_column([['a' => &$x]], null); $x = 5; var_dump($r);
