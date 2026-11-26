<?php
// Comparisons PHP throws for, where an array or an object is met again on the left side.
function t($label, $v) { echo $label, " => "; var_dump($v); }
function e($label, $t) { echo $label, " => ", get_class($t), ": ", $t->getMessage(), " @", $t->getLine(), " ", count($t->getTrace()), "\n"; }
$a = new stdClass; $a->self = $a;
$b = new stdClass; $b->self = $b;
$x = [1]; $x[] = &$x;
$y = [1]; $y[] = &$y;
try { t('obj ==', $a == $b); } catch (Throwable $t) { e('obj ==', $t); }
try { t('obj !=', $a != $b); } catch (Throwable $t) { e('obj !=', $t); }
try { t('obj <', $a < $b); } catch (Throwable $t) { e('obj <', $t); }
try { t('obj <=>', $a <=> $b); } catch (Throwable $t) { e('obj <=>', $t); }
try { t('obj == same', $a == $a); } catch (Throwable $t) { e('obj == same', $t); }
try { t('obj ===', $a === $b); } catch (Throwable $t) { e('obj ===', $t); }
try { t('arr ==', $x == $y); } catch (Throwable $t) { e('arr ==', $t); }
try { t('arr ===', $x === $y); } catch (Throwable $t) { e('arr ===', $t); }
try { t('arr <', $x < $y); } catch (Throwable $t) { e('arr <', $t); }
try { t('arr >=', $x >= $y); } catch (Throwable $t) { e('arr >=', $t); }
try { t('arr == same', $x == $x); } catch (Throwable $t) { e('arr == same', $t); }
try { t('arr === same', $x === $x); } catch (Throwable $t) { e('arr === same', $t); }
try { t('in_array', in_array($a, [$b])); } catch (Throwable $t) { e('in_array', $t); }
try { t('in_array strict', in_array($a, [$b], true)); } catch (Throwable $t) { e('in_array strict', $t); }
try { t('array_search', array_search($x, [$y])); } catch (Throwable $t) { e('array_search', $t); }
try { t('max', max($x, $y)); } catch (Throwable $t) { e('max', $t); }
try { t('match', match($a) { $b => 1, default => 2 }); } catch (Throwable $t) { e('match', $t); }
try { switch ($a) { case $b: t('switch', 1); break; default: t('switch', 2); } } catch (Throwable $t) { e('switch', $t); }
$f = [[[1]]]; $g = [1]; $g[0] = &$g;
try { t('finite == rec', $f == $g); } catch (Throwable $t) { e('finite == rec', $t); }
try { t('rec == finite', $g == $f); } catch (Throwable $t) { e('rec == finite', $t); }
try { t('finite === rec', $f === $g); } catch (Throwable $t) { e('finite === rec', $t); }
try { t('rec === finite', $g === $f); } catch (Throwable $t) { e('rec === finite', $t); }
try { t('finite < rec', $f < $g); } catch (Throwable $t) { e('finite < rec', $t); }
try { t('rec < finite', $g < $f); } catch (Throwable $t) { e('rec < finite', $t); }
$q = new stdClass; $q->a = $q; $p = new stdClass; $p->a = new stdClass; $p->a->a = 1; $p->a->b = 2;
try { t('obj rec == finite, counts differ', $q == $p); } catch (Throwable $t) { e('obj rec == finite, counts differ', $t); }
$r = [1, 2]; $r[] = &$r; $s = [1, 3]; $s[] = &$s;
try { t('differ first', $r == $s); } catch (Throwable $t) { e('differ first', $t); }
$u = [1]; $u[] = &$u; $v = [1, [1, 2, 3]];
try { t('rec left, counts differ', $u == $v); } catch (Throwable $t) { e('rec left, counts differ', $t); }
try { t('rec left, counts differ ===', $u === $v); } catch (Throwable $t) { e('rec left, counts differ ===', $t); }
$m = [1]; $m[] = &$m; $n = [1]; $n[] = &$m;
try { t('shared inner', $m == $n); } catch (Throwable $t) { e('shared inner', $t); }
try { t('shared inner rev', $n == $m); } catch (Throwable $t) { e('shared inner rev', $t); }
$o1 = new stdClass; $o1->x = $o1; $o2 = new stdClass; $o2->x = $o1;
try { t('obj shared', $o1 == $o2); } catch (Throwable $t) { e('obj shared', $t); }
try { t('obj shared rev', $o2 == $o1); } catch (Throwable $t) { e('obj shared rev', $t); }
class K {} $k = new stdClass; $k->a = $k; $j = new stdClass; $j->a = new K;
try { t('obj rec, class differs', $k == $j); } catch (Throwable $t) { e('obj rec, class differs', $t); }
$w = [1]; $w[] = &$w; $w2 = $w;
try { t('rec vs copy', $w == $w2); } catch (Throwable $t) { e('rec vs copy', $t); }
$z = [NAN]; $z2 = $z;
try { t('nan same', $z == $z); } catch (Throwable $t) { e('nan same', $t); }
try { t('nan copy', $z == $z2); } catch (Throwable $t) { e('nan copy', $t); }
try { t('nan copy ===', $z === $z2); } catch (Throwable $t) { e('nan copy ===', $t); }
try { t('nan apart', $z == [NAN]); } catch (Throwable $t) { e('nan apart', $t); }
echo "end\n";
