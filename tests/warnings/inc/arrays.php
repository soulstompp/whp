<?php
// Every place PHP warns of or deprecates what an array or a value taken as one meets, each going
// on with PHP's value.
$arr = [1]; $n = null; $i = 5; $t = true; $ff = false; $fl = 1.5; $str = "abc";
echo "echo: ", $arr, "\n";
print $arr; echo "\n";
echo "joined: " . $arr . "\n";
echo "interpolated: $arr\n";
$c = "x"; $c .= $arr; echo "compound: $c\n";
echo "(string): ", (string) $arr, "\n";
echo "strval: ", strval($arr), "\n";
echo "implode: ", implode(",", [[1], 2]), "\n";
echo "sprintf: ", sprintf("%s-%d", $arr, 3), "\n";
$s = $arr; settype($s, "string"); echo "settype: $s\n";
${"Array"} = "named"; echo "name read: ", $$arr, "\n";
$$arr = "written"; echo "name written: ", ${"Array"}, "\n";
echo "offset null: "; var_dump($n[0]);
echo "offset int: "; var_dump($i[0]);
echo "offset true: "; var_dump($t["k"]);
echo "offset false: "; var_dump($ff[0]);
echo "offset float nested: "; var_dump($fl[0][1]);
echo "offset quiet: "; var_dump($i[0] ?? "d", isset($i[0]), empty($n[0]));
$e = []; echo "nested: "; var_dump($e['x']['y']);
echo "unset variable's offset: "; var_dump($undef[0]);
echo "foreach null:\n"; foreach ($n as $v) { echo "never\n"; }
echo "foreach int:\n"; foreach ($i as $k => $v) { echo "never\n"; }
echo "foreach string:\n"; foreach ($str as $v) { echo "never\n"; }
echo "foreach float by reference:\n"; foreach ($fl as &$v) { echo "never\n"; }
echo "foreach false by reference:\n"; foreach ($ff as &$v) {}
echo "foreach unset by reference:\n"; foreach ($nope as &$v) {}
var_dump(isset($nope));
$aa = ['k' => 5]; foreach ($aa['k'] as &$v) {} foreach ($aa['m'] as &$v) {} var_dump($aa);
echo "foreach temporary by reference:\n"; foreach (f5() as &$v) {}
function f5() { return 5; }
$w = [1, 2]; foreach ($w as &$v) { $w = 7; } unset($v); echo "replaced: "; var_dump($w);
echo "list in foreach:\n"; foreach ([1, null, "s"] as [$x]) { var_dump($x); }
[$p, $q] = 5; var_dump($p, $q);
[$p] = true; var_dump($p);
['a' => $p] = "str"; var_dump($p);
[$p, [$q]] = [1, 2]; var_dump($p, $q);
list($p) = 1.5; var_dump($p);
$b = false; $b[] = 1; var_dump($b);
$b = false; $b['k']['j'] = 1; var_dump($b);
$b = false; $b['k'] .= "x"; var_dump($b);
$b = false; $r = &$b[0]; var_dump($b);
$b = false; unset($b['x']); var_dump($b);
$b = ['a' => false]; unset($b['a'][0]); var_dump($b);
$c = []; $c[null] = 1; var_dump($c);
var_dump(isset($c[null]), $c[null] ?? 'd', $c[null]);
$d = [null => 2]; var_dump($d);
[null => $p] = ['' => 3]; var_dump($p);
unset($c[null]); var_dump($c);
echo "array_fill_keys: "; var_dump(array_fill_keys([[1], 'a'], 0));
echo "array_combine: "; var_dump(array_combine([[1]], [5]));
echo "end\n";
