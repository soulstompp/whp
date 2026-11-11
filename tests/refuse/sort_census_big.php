<?php
// The sort census, written by docs/plans/whp/sorting.nu. Each line: kind fn flag i: ok | BAD why.
$total = 0; $bad = 0; $mtotal = 0; $mbad = 0;

function cmp($flag, $a, $b) {
    if ($flag === SORT_STRING) { return strcmp((string)$a, (string)$b) <=> 0; }
    return $a <=> $b;
}

function kind_ok($kind, $xs) {
    foreach ($xs as $x) {
        $ok = match ($kind) {
            'int', 'kint' => is_int($x),
            'float' => is_float($x) && is_finite($x),
            'num', 'numbig' => is_int($x) || (is_float($x) && is_finite($x)) || (is_string($x) && is_numeric($x)),
            'numstr', 'knumstr' => is_string($x) && is_numeric($x),
            'str', 'kstr' => is_string($x) && !is_numeric($x),
            'bool' => is_bool($x),
            'null' => $x === null,
            'mixed' => true,
        };
        if (!$ok) { return var_export($x, true); }
    }
    return null;
}

function show($a) {
    $p = [];
    foreach ($a as $k => $v) { $p[] = var_export($k, true) . '=>' . var_export($v, true); }
    return '[' . implode(', ', $p) . ']';
}

// $o against $in: the same pairs, every pair (not only adjacent ones) in order by the
// comparison, and every tie in input order.
function verdict($in, $o, $flag, $bykey, $rev) {
    if (count($o) !== count($in)) { return 'count'; }
    foreach ($o as $k => $v) {
        if (!array_key_exists($k, $in) || $in[$k] !== $v) { return 'pairs'; }
    }
    $pos = []; $i = 0;
    foreach ($in as $k => $v) { $pos[$k] = $i++; }
    $ks = array_keys($o); $vs = array_values($o);
    $n = count($ks);
    for ($i = 0; $i < $n; $i++) {
        for ($j = $i + 1; $j < $n; $j++) {
            $x = $bykey ? $ks[$i] : $vs[$i];
            $y = $bykey ? $ks[$j] : $vs[$j];
            $c = $rev ? cmp($flag, $y, $x) : cmp($flag, $x, $y);
            if ($c > 0) { return "order $i $j"; }
            if ($c === 0 && $pos[$ks[$i]] > $pos[$ks[$j]]) { return "unstable $i $j"; }
        }
    }
    return null;
}

function run($kind, $fn, $flag, $in, $i) {
    global $total, $bad, $mtotal, $mbad;
    $fname = $flag === SORT_STRING ? 'SORT_STRING' : 'SORT_REGULAR';
    $bykey = $fn === 'ksort' || $fn === 'krsort';
    $rev = $fn === 'rsort' || $fn === 'arsort' || $fn === 'krsort';
    $why = null;
    $k = kind_ok($kind, $bykey ? array_keys($in) : array_values($in));
    if ($k !== null) { $why = "kind $k"; }
    $a = $in;
    $r = match ($fn) {
        'sort' => sort($a, $flag), // refused here
        'rsort' => rsort($a, $flag),
        'asort' => asort($a, $flag),
        'arsort' => arsort($a, $flag),
        'ksort' => ksort($a, $flag),
        'krsort' => krsort($a, $flag),
    };
    if ($r !== true) { $why ??= 'returned ' . var_export($r, true); }
    if ($fn === 'sort' || $fn === 'rsort') {
        // sort and rsort: asort or arsort of the same input, checked, then its values.
        $ref = $in;
        if ($fn === 'sort') { asort($ref, $flag); } else { arsort($ref, $flag); }
        $why ??= verdict($in, $ref, $flag, false, $rev);
        if (array_values($ref) !== $a) { $why ??= 'differs from a' . substr($fn, 0, -4) . 'sort ' . show($ref); }
    } else {
        $why ??= verdict($in, $a, $flag, $bykey, $rev);
    }
    $line = "$kind $fn $fname $i: ";
    $line .= $why === null ? 'ok' : "BAD $why len=" . count($in) . ' in=' . show($in) . ' out=' . show($a);
    echo $line, "\n";
    if ($kind === 'mixed') { $mtotal++; if ($why !== null) { $mbad++; } }
    else { $total++; if ($why !== null) { $bad++; } }
}


run('numbig', 'sort', SORT_REGULAR, [9.007199254740992E+15, '9223372036854775808', 9.007199254740992E+15, PHP_INT_MAX, 9007199254740993, PHP_INT_MIN, '9007199254740993', '9223372036854775807', PHP_INT_MIN], 9);

echo "total $total bad $bad\n";
