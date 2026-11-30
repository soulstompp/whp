<?php
// An operator before a place an assignment follows takes the assignment whole: PHP reads
// `@$a = $b` as `@($a = $b)` and `!$a = 5` as `!($a = 5)`.
@$a = $b;
var_dump($a);
@$x['k'] = $y;
var_dump($x);
$r = @$c = $d;
var_dump($r, $c);
@$e .= $f;
var_dump($e);
@$g = 5;
@$h = $u['k'];
var_dump($g, $h, error_get_last()['message'] ?? null);
function f() { @$z = $w; return $z; }
var_dump(f());
if (!$i = 5) { echo "no\n"; } else { echo "yes $i\n"; }
$j = -$k = 3; var_dump($j, $k);
$l = (string)$m = 4; var_dump($l, $m);
$n = ~$o = 1; var_dump($n, $o);
$p = !$q .= 'x'; var_dump($p, $q);
$s = !$t ??= 0; var_dump($s, $t);
$v = @$w[1] = 2; var_dump($v, $w);
$aa = !$bb = &$i; var_dump($aa, $bb);
$cc = 1 + @$dd = 2; var_dump($cc, $dd);
$ee = !$ff = 0 || 1; var_dump($ee, $ff);
[$gg, $hh] = [!$ii = 1, @$jj = $kk]; var_dump($gg, $hh, $ii, $jj);
try { $ll = !$mm->t = 0; } catch (Error $err) { echo $err->getMessage(), "\n"; }
