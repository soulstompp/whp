<?php
// Wave 10c: a census of sort, rsort, asort, arsort and array_unique over objects of one class whose
// properties are drawn from pools PHP's comparison orders: numbers and numeric strings, other
// strings, bools, arrays.
class O { public $a; public $b; function __construct($a, $b) { $this->a = $a; $this->b = $b; } }
$seed = 5;
function draw($n) { global $seed; $seed = ($seed * 1103515245 + 12345) % 2147483648; return intdiv($seed, 65536) % $n; }
$pools = [[0, 1, 2, 3, -1, 2.5, '2', '1.5'], ['a', 'b', 'B', 'ab', ''], [true, false], [[1], [0], [1, 2], [], [2, 0]]];
function sh($a) { $o = []; foreach ($a as $k => $v) { $o[] = $k . ':' . json_encode([$v->a, $v->b]); } return implode(' ', $o); }
for ($n = 0; $n < 400; $n++) {
    $pa = $pools[draw(4)]; $pb = $pools[draw(4)];
    $xs = []; $len = draw(9) + 2;
    for ($i = 0; $i < $len; $i++) { $k = draw(3) == 0 ? 'k' . draw(20) : $i; $xs[$k] = new O($pa[draw(count($pa))], $pb[draw(count($pb))]); }
    $s = $xs; sort($s); $r = $xs; rsort($r); $as = $xs; asort($as); $ar = $xs; arsort($ar);
    echo $n, ' ', sh($s), ' | ', sh($r), ' | ', sh($as), ' | ', sh($ar), ' | ', implode(',', array_keys(array_unique($xs, SORT_REGULAR))), "\n";
}
