<?php
class P { public $v = 1; public $arr = []; public $s = "a"; public int $t = 0; public ?array $na = null; }
echo "1: "; $p = new P; $r = &$p->v; $r = 5; echo $p->v, "\n";
echo "2: "; $q = clone $p; $q->v = 9; echo $p->v, "\n";
echo "3: "; $p->arr[] = 1; $p->arr[] = 2; $p->arr['k'] = 3; echo implode(",", $p->arr), "\n";
echo "4: "; $p->s .= "b"; $p->s .= 1; echo $p->s, "\n";
echo "5: "; $p->arr[0] += 10; $p->arr['k']++; echo implode(",", $p->arr), "\n";
echo "6: "; $p->t += 5; $p->t++; echo $p->t, "\n";
echo "7: "; $p->na[] = 1; var_dump($p->na);
echo "8: "; $rt = &$p->t; try { $rt = "x"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "9: "; $rt = "42"; var_dump($p->t);
echo "10: "; function addone(&$x) { $x++; } addone($p->t); echo $p->t, "\n";
echo "11: "; $o = new P; foreach ([1, 2, 3] as $i) $o->arr[] = $i * 2; echo count($o->arr), "\n";
echo "12: "; $o->arr[5][] = 'n'; echo $o->arr[5][0], "\n";
echo "13: "; $m = new P; $m->arr = ['a' => ['b' => 1]]; $m->arr['a']['b'] = 2; $m->arr['a']['c'] = 3; echo json_encode($m->arr), "\n";
echo "14: "; $n = new P; $alias = &$n->arr; $alias[] = 'x'; echo count($n->arr), "\n";
echo "15: "; $c = new P; $a2 = $c->arr; $a2[] = 1; echo count($c->arr), "\n";
echo "16: "; $e = new P; $e->arr = [3, 1, 2]; sort($e->arr); echo implode(",", $e->arr), "\n";
echo "17: "; $f = new P; array_push($f->arr, 1, 2); echo count($f->arr), "\n";
echo "18: "; $g = new P; [$g->v, $g->s] = [10, 'z']; echo $g->v, $g->s, "\n";
echo "19: "; $h = new P; foreach ([7] as $h->v) {} echo $h->v, "\n";
echo "20: "; $i = new P; $i->arr = [1, 2]; foreach ($i->arr as &$val) { $val *= 10; } unset($val); echo implode(",", $i->arr), "\n";
echo "21: "; $j = new P; $j->v = &$j->s; $j->s = 'shared'; echo $j->v, "\n";
echo "22: "; var_dump($j);
echo "23: "; $k = new P; $k->s[0] = 'Z'; echo $k->s, "\n";
echo "24: "; $l = new P; $l->v = null; $l->v[] = 1; var_dump($l->v);
echo "25: "; $st = new P; $st->arr['x'] ??= 'def'; echo $st->arr['x'], "\n";
echo "26: "; $u = new P; unset($u->arr[0]); $u->arr = [1, 2]; unset($u->arr[0]); echo json_encode($u->arr), "\n";
echo "27: "; $w = new P; $w->v = 'abc'; $w->v .= $w->v; echo $w->v, "\n";
echo "28: "; $x = new P; $x->t -= 3; $x->t *= 2; $x->t **= 2; echo $x->t, "\n";
echo "29: "; $y = new P; try { $y->t .= "x"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "30: "; $z = new P; $z->arr = [1]; $copy = $z->arr; $z->arr[] = 2; echo count($copy), count($z->arr), "\n";
echo "31: "; $aa = new P; $aa->arr[] = new P; $aa->arr[0]->arr[] = 'nested'; echo $aa->arr[0]->arr[0], "\n";
echo "32: "; $bb = new P; $bb->arr = ['n' => 1]; $refn = &$bb->arr['n']; $cc = clone $bb; $cc->arr['n'] = 2; echo $bb->arr['n'], "\n";
// 33: in obj_propref_later.php
echo "34: "; $ee = new P; $ee->t = 5; $tt = &$ee->t; try { $tt = null; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "35: "; $ff = new P; $ff->s = "1"; $ff->s += 1; var_dump($ff->s);
echo "36: "; $gg = new P; $gg->arr['list'][] = 1; $gg->arr['list'][] = 2; $gg->arr['n'] = count($gg->arr['list']); echo json_encode($gg->arr), "\n";
echo "37: "; $hh = new P; $hh->v = 1; $hh->v <<= 3; $hh->v |= 1; echo $hh->v, "\n";
echo "38: "; $ii = new P; $ii->v = [1, 2]; [$a1, $a2] = $ii->v; [$ii->arr['x'], $ii->arr['y']] = $ii->v; echo $a1, $a2, json_encode($ii->arr), "\n";
echo "39: "; $jj = new P; $jj->v = null; $jj->v .= "s"; var_dump($jj->v);
echo "40: "; $kk = new P; $kk->arr = [1, 2, 3]; foreach ($kk->arr as $k => $vv) { if ($k == 0) $kk->arr[] = 4; } echo count($kk->arr), "\n";
