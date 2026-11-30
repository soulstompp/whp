<?php
// array_rand() and Randomizer::pickArrayKeys() of one key from arrays elements were removed from:
// the draw over the places PHP holds them in, the empty ones among them and none past the last
// element, or over the elements where fewer than half the places hold one; each draw twice and
// the engine after.
function draws($name, $a) {
    $o = [];
    for ($s = 1; $s <= 16; $s++) { mt_srand($s); $o[] = array_rand($a) . '/' . array_rand($a) . '/' . array_rand($a); }
    echo $name, ': ', implode(',', $o), "\n";
    $o = [];
    for ($s = 1; $s <= 16; $s++) { $r = new Random\Randomizer(new Random\Engine\Mt19937($s)); $o[] = $r->pickArrayKeys($a, 1)[0] . '/' . $r->pickArrayKeys($a, 1)[0] . '/' . $r->nextInt(); }
    echo $name, ' (pick): ', implode(',', $o), "\n";
}
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); draws('hash mid', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['x']); draws('hash first', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['z']); draws('hash last', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3, 'w' => 4]; unset($a['z'], $a['w']); draws('hash last two', $a);
$a = [1, 2, 3, 4, 5]; unset($a[1]); draws('list 1', $a);
$a = [1, 2, 3, 4, 5]; unset($a[4]); draws('list last', $a);
$a = [1, 2, 3, 4, 5]; unset($a[3], $a[4]); draws('list last two', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); $a['w'] = 4; draws('hash mid then add', $a);
$a = [1, 2, 3, 4, 5]; unset($a[1]); $a[] = 9; draws('list 1 then append', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); $b = $a; $b['q'] = 1; draws('hash copy written', $b);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); $b = $a; draws('hash copy', $b);
function f($x) { $x['k'] = 1; return $x; }
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); draws('hash through a call', f($a));
$a = []; for ($i = 0; $i < 7; $i++) { $a["k$i"] = $i; } unset($a['k2'], $a['k5']); draws('hash 7', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['x'], $a['y']); draws('one left', $a);
$a = ['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4, 'e' => 5, 'f' => 6, 'g' => 7]; unset($a['a'], $a['b'], $a['d'], $a['e']); draws('three of seven', $a);
$a = ['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4, 'e' => 5, 'f' => 6, 'g' => 7]; unset($a['a'], $a['b'], $a['d']); draws('four of seven', $a);
$a = range(1, 7); unset($a[0], $a[1], $a[2], $a[4]); draws('list three of seven', $a);
$a = range(1, 7); unset($a[0], $a[1], $a[2]); draws('list four of seven', $a);
$a = ['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4, 'e' => 5, 'f' => 6]; unset($a['a'], $a['c'], $a['e']); draws('half of six', $a);
$a = ['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4, 'e' => 5, 'f' => 6]; unset($a['a'], $a['b'], $a['c'], $a['e']); draws('two of six', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); $a['y'] = 5; draws('hash mid back', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); foreach ($a as &$v) { $v++; } unset($v); draws('by ref loop', $a);
$a = ['x' => 1, 'y' => 2, 'z' => 3]; unset($a['y']); $c = [$a]; draws('nested', $c[0]);
