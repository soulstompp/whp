<?php
// Every place a variable not set or an array key not set is read aloud, each printing PHP's
// warning and reading null.
echo "read: [", $u1, "]\n";
echo "interpolated: <$u2>\n";
$h = <<<EOT
heredoc $u3 end
EOT;
echo $h, "\n";
$n = "u4";
echo "named: [", $$n, "]\n";
echo "braced: [", ${"a b"}, "]\n";
$name_of = null;
echo "null name: [", $$name_of, "]\n";
echo "global: [", $GLOBALS['u5'], "]\n";
echo "global int: [", $GLOBALS[7], "]\n";
echo "global this: [", $GLOBALS['this'], "]\n";
function in_fn() {
    $n = "this";
    echo "fn this: [", $$n, "]\n";
    $g = "GLOBALS";
    echo "fn GLOBALS: [", $$g, "]\n";
    echo "fn global: [", $GLOBALS['u6'], "]\n";
    return $local_u;
}
var_dump(in_fn());
function take($p) { return $p; }
var_dump(take($u7));
var_dump(take($GLOBALS['u8']));
var_dump(is_array($u9));
$c1++;
var_dump($c1);
++$c2;
var_dump($c2);
$c3 .= "x";
$c4 -= 2;
$c5 += 1;
$c6 *= 2;
var_dump($c3, $c4, $c5, $c6);
$m = "c7";
$$m++;
$m = "c8";
$$m .= "y";
$GLOBALS['c9'] .= "z";
var_dump($c7, $c8, $c9);
$a = [1 => 'a'];
echo "key: [", $a['s'], "]\n";
echo "int key: [", $a[3], "]\n";
echo "true key: [", $a[true], "]\n";
echo "false key: [", $a[false], "]\n";
echo "whole float key: [", $a[2.0], "]\n";
echo "numeric string key: [", $a["7"], "]\n";
echo "leading zero key: [", $a["01"], "]\n";
echo "blank key: [", $a[" 1"], "]\n";
echo "empty key: [", $a[''], "]\n";
echo "negative key: [", $a[-2], "]\n";
echo "least key: [", $a[PHP_INT_MIN], "]\n";
echo "in string: {$a[5]}|$a[6]|\n";
echo "quiet: ", $a['q'] ?? 'dflt', " ", isset($a['q']) ? 'set' : 'unset', " ", empty($a['q']) ? 'empty' : 'full', "\n";
echo "quiet var: ", $qv ?? 'dflt', " ", isset($qv) ? 'set' : 'unset', "\n";
$b = [];
$b['k']++;
++$b['j'];
$b['s'] .= 'x';
$b[3] += 4;
$b[-2] -= 1;
$b["7"] |= 1;
$b['p'][] .= 'x';
$b['x']['y'] = 1;
$b['r']['t'] .= 'q';
var_dump($b);
$d1['k'] .= 'x';
$d2[] .= 'x';
$d3['k']++;
var_dump($d1, $d2, $d3);
function op_in_fn($p) { $p['x'] *= 2; return $p; }
var_dump(op_in_fn(['y' => 1]));
[$l1, $l2] = [1];
['x' => $l3, 'y' => $l4] = ['y' => 2];
[[$l5, $l6]] = [[1]];
[$l7, [$l8]] = [1];
[$l9] = $nope;
var_dump($l1, $l2, $l3, $l4, $l5, $l6, $l7, $l8, $l9);
foreach ([[1], [2, 3]] as [$f1, $f2]) {
    var_dump($f2);
}
unset($nope1[0]);
unset($nope2['a']['b']);
unset($GLOBALS['nope3'][0]);
$un = "nope4";
unset($$un[0]);
function unset_in_fn() { unset($GLOBALS['nope5'][0]); unset($local_nope[1]); }
unset_in_fn();
$arr = [];
unset($arr['x']['y']);
$w = $u10 . $u11;
echo "sites end\n";
