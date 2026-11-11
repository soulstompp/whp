<?php
// Compound assignment, ??= and ++/-- on array elements: every operator, nested paths, arrays
// shared before the write, elements that are references, writes inside a function, and .= grown
// in a loop.
function s($v) {
    if (gettype($v) !== 'array') { return var_export($v, true); }
    $o = '[';
    foreach ($v as $k => $x) { $o .= $k . '=>' . s($x) . ','; }
    return $o . ']';
}
function show($v) { echo s($v), "\n"; }
$a = ['n' => 10, 's' => 'ab', 'f' => 1.5];
echo "1: "; $a['n'] += 5; echo $a['n'], "\n";
echo "2: "; $a['n'] -= 3; echo $a['n'], "\n";
echo "3: "; $a['n'] *= 4; echo $a['n'], "\n";
echo "4: "; $a['n'] /= 8; echo $a['n'], "\n";
echo "5: "; $a['n'] /= 4; echo $a['n'], "\n";
echo "6: "; $a['m'] = 17; $a['m'] %= 5; echo $a['m'], "\n";
echo "7: "; $a['m'] **= 3; echo $a['m'], "\n";
echo "8: "; $a['m'] &= 6; echo $a['m'], "\n";
echo "9: "; $a['m'] |= 9; echo $a['m'], "\n";
echo "10: "; $a['m'] ^= 3; echo $a['m'], "\n";
echo "11: "; $a['m'] <<= 2; echo $a['m'], "\n";
echo "12: "; $a['m'] >>= 1; echo $a['m'], "\n";
echo "13: "; $a['s'] .= 'cd'; echo $a['s'], "\n";
echo "14: "; echo $a['s'] .= 'e', " ", $a['s'], "\n";
echo "15: "; echo $a['m'] += 1, "\n";
echo "16: "; $x = $a['f']++; echo $x, " ", $a['f'], "\n";
echo "17: "; $x = ++$a['f']; echo $x, " ", $a['f'], "\n";
echo "18: "; $x = $a['f']--; echo $x, " ", $a['f'], "\n";
echo "19: "; $x = --$a['f']; echo $x, " ", $a['f'], "\n";
echo "20: "; $b = [[1, 2], [3, [4, 5]]]; $b[1][1][0] += 10; $b[0][1]++; show($b);
echo "21: "; $c = ['k' => 1]; $d = $c; $c['k'] += 1; echo $c['k'], " ", $d['k'], "\n";
echo "22: "; $c = ['k' => ['j' => 1]]; $d = $c; $c['k']['j']++; echo $c['k']['j'], " ", $d['k']['j'], "\n";
echo "23: "; $e = ['k' => 1]; $r = &$e['k']; $e['k'] += 1; echo $r, "\n";
echo "24: "; $r++; echo $e['k'], "\n";
echo "25: "; $e['k'] .= 'z'; echo $r, "\n";
echo "26: "; $f = $e; $f['k'] .= 'y'; echo $e['k'], " ", $f['k'], "\n";
echo "27: "; $g = []; $g['k'] ??= 'dflt'; echo $g['k'], "\n";
echo "28: "; $g['k'] ??= 'other'; echo $g['k'], "\n";
echo "29: "; $g['p']['q'] ??= 7; show($g);
echo "30: "; echo $g['p']['q'] ??= 8, "\n";
echo "31: "; $g['n'] = null; $g['n'] ??= 'was null'; echo $g['n'], "\n";
echo "32: "; $u ??= 'u set'; echo $u, "\n";
echo "33: "; $w['a']['b'] ??= 'deep'; show($w);
function bump($p) { $p['k'] += 1; $p['s'] .= '!'; $p['k']++; return $p; }
echo "34: "; $h = ['k' => 1, 's' => 'hi']; $h2 = bump($h); show($h); show($h2);
function deep($p) { $p['a']['b'] *= 3; $p['a']['c'] ??= 'c'; return $p; }
echo "35: "; $h = ['a' => ['b' => 2]]; $h2 = deep($h); show($h); show($h2);
echo "36: "; $t = ['k' => '']; for ($i = 0; $i < 1000; $i++) { $t['k'] .= 'x'; } echo strlen($t['k']), "\n";
echo "37: "; $t = ['a' => ['b' => '']]; for ($i = 0; $i < 500; $i++) { $t['a']['b'] .= 'xy'; } echo strlen($t['a']['b']), "\n";
echo "38: "; $n = [0]; for ($i = 0; $i < 10; $i++) { $n[0]++; } echo $n[0], "\n";
echo "39: "; $n = [PHP_INT_MAX]; $n[0]++; var_dump($n[0]);
echo "40: "; $n = [PHP_INT_MIN]; $n[0]--; var_dump($n[0]);
echo "41: "; $n = ['z' => null]; $n['z']++; var_dump($n['z']);
echo "42: "; $n = ['k' => '5']; $n['k'] += 1; var_dump($n['k']);
echo "43: "; $n = ['k' => 5]; $n['k'] .= 5; var_dump($n['k']);
echo "44: "; $n = [1 => 2]; $n[1] **= -1; var_dump($n[1]);
echo "45: "; $i = 1; $n = [1 => 1, 2 => 10]; $n[$i++] += $i; show($n); echo $i, "\n";
echo "46: "; $n = ['k' => 3]; $n['k'] += $n['k'] *= 2; var_dump($n['k']);
echo "47: "; $s = ['x' => 'a']; $q = $s['x']; $s['x'] .= 'b'; echo $q, " ", $s['x'], "\n";
echo "48: "; $m = ['k' => 1]; $rr = &$m; $m['k'] += 5; echo $rr['k'], "\n";
echo "49: "; $o = [[0]]; $p2 = &$o[0]; $p2[0] += 2; $o[0][0]++; echo $p2[0], " ", $o[0][0], "\n";
echo "50: "; $n = ['k' => 3]; $n['k'] .= ''; var_dump($n['k']);
echo "51: "; $n = ['k' => true]; $n['k'] += 1; var_dump($n['k']);
echo "52: "; $n = ['k' => 7]; $n['k'] ??= 9; var_dump($n['k']);
echo "53: "; $n = [false]; $n[0] ??= 9; var_dump($n[0]);
echo "54: "; $n = []; $n[3] ??= 'a'; $n[] = 'b'; show($n);
echo "55: "; $n = ['k' => 2.5]; $n['k'] *= 2; var_dump($n['k']);
echo "56: "; $n = ['k' => 7]; $n['k'] /= 2; var_dump($n['k']);
echo "57: "; $n = ['k' => 7]; $n['k'] %= -3; var_dump($n['k']);
echo "58: "; $n = ['k' => 1]; $n['k'] <<= 64; var_dump($n['k']);
echo "59: "; $n = ['k' => -8]; $n['k'] >>= 70; var_dump($n['k']);
echo "60: "; $n = ['k' => 'ab']; $n['k'] ^= 'AB'; var_dump($n['k'] === "  ");
echo "61: "; $n = []; $n[] += 1; $n[] .= 'x'; $n[] *= 3; show($n);
echo "62: "; $n = [5 => 'q']; $x = ($n[] .= 'x'); show($n); var_dump($x);
echo "63: "; $n = []; $x = $n[]++; $y = ++$n[]; var_dump($x, $y); show($n);
echo "64: "; $nl = null; $nl[] .= 'x'; $nl['k'] = 1; $nl[]++; show($nl);
echo "65: "; $n = ['p' => [], 'q' => null]; $n['p'][] *= 3; $n['q'][] .= 'y'; show($n);
function key1() { echo "key "; return 'k'; }
function val1() { echo "value "; return 1; }
echo "66: "; $n = ['k' => null]; $n[key1()] ??= val1(); $n[key1()] ??= val1(); show($n);
echo "67: "; $n = ['k' => 1]; $n[key1()] += val1(); show($n);
echo "68: "; $n = ['k' => 1]; $n['k'] += $n['j'] ?? 5; show($n);
echo "69: "; $x1 = 1; $x1 ??= 2; $x2 = null; echo $x2 ??= 'v', " ", $x1, $x2, "\n";
echo "70: "; $n = ['k' => 1]; $bb = &$n; $bb['k'] .= 'x'; echo $n['k'], "\n";
echo "71: "; $str = 'abc'; $x = ($str[1] ??= 'x'); var_dump($x, $str);
echo "72: "; $n = ['k' => 'abc']; $n['k'][1] ??= 'z'; show($n);
echo "73: "; $n = ['k' => 5]; $n['k'] ??= $undefined; show($n);
echo "74: "; $n = [1]; $n[true] ??= 2; $n[1.0] ??= 3; show($n);
echo "75: "; $n = ['a' => ['b' => ['c' => 1]]]; $k = 'b'; $n['a'][$k]['c'] <<= 3; $n['a'][$k]['d'] ??= $n['a'][$k]['c'] - 1; show($n);
echo "76: "; $n = [1, 2, 3]; for ($i = 0; $i < 3; $i++) { $n[$i] *= $n[$i]; } show($n);
function grow($p) { for ($i = 0; $i < 300; $i++) { $p['s'] .= 'ab'; } return strlen($p['s']); }
echo "77: "; $h = ['s' => '']; echo grow($h), " ", strlen($h['s']), "\n";
echo "78: "; $h = ['s' => 'x']; $hr = &$h['s']; for ($i = 0; $i < 5; $i++) { $h['s'] .= $i; } echo $hr, "\n";
function held() { $a = ['k' => 'a']; $r = &$a['k']; $a['k'] .= 'b'; $r .= 'c'; $a['n'] = 1; $q = &$a['n']; $a['n']++; $q *= 5; return $a; }
echo "79: "; $h = held(); show($h); $h['k'] .= 'd'; show($h);
echo "80: "; $n = ['k' => 'ab']; $n['k'] .= $n['k']; $n['k'] .= $n['k']; echo $n['k'], "\n";
echo "81: "; $count = []; foreach (['a', 'b', 'a', 'c', 'a', 'b'] as $word) { $count[$word] ??= 0; $count[$word]++; } show($count);
echo "82: "; $n = ['1' => 1, '01' => 1]; $n[1] += 1; $n['1'] += 1; $n['01'] .= '!'; show($n);
echo "83: "; $grid = [[0, 0], [0, 0]]; for ($i = 0; $i < 2; $i++) { for ($j = 0; $j < 2; $j++) { $grid[$i][$j] += $i * 2 + $j; $grid[$i][$j] **= 2; } } show($grid);
echo "84: "; $n = ['k' => 1]; $copy = $n; $alias = &$n['k']; $copy['k'] -= 1; $n['k'] -= 2; show($copy); show($n); echo $alias, "\n";
echo "85: "; $n = ['a' => ['x' => 1]]; $inner = $n['a']; $n['a']['x'] |= 6; show($inner); show($n);
