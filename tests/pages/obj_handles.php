<?php
class H { public $v = 0; }
echo "1: "; $a = new H; $b = $a; $b->v = 1; echo $a->v, "\n";
echo "2: "; function inc($o) { $o->v++; } inc($a); echo $a->v, "\n";
echo "3: "; function repl($o) { $o = new H; $o->v = 99; } repl($a); echo $a->v, "\n";
echo "4: "; function replr(&$o) { $o = new H; $o->v = 99; } replr($a); echo $a->v, $b->v, "\n";
echo "5: "; $c = new H; $d = &$c; $d = new H; $d->v = 5; echo $c->v, "\n";
echo "6: "; $e = new H; $f = $e; $f = null; var_dump($e);
echo "7: "; $arr = [new H]; $copy = $arr; $copy[0]->v = 3; echo $arr[0]->v, "\n";
echo "8: "; $o1 = new H; $o2 = new H; var_dump($o1 == $o2, $o1 === $o2, $o1 != $o2, $o1 !== $o2);
echo "9: "; $o2->v = 1; var_dump($o1 == $o2);
echo "10: "; $o3 = $o1; var_dump($o1 === $o3);
echo "11: "; class H2 { public $v = 0; } var_dump(new H == new H2);
echo "12: "; $p = new stdClass; $p->a = 1; $q = new stdClass; $q->a = "1"; var_dump($p == $q);
echo "13: "; $s = new stdClass; $s->a = 1; $s->b = 2; $t = new stdClass; $t->b = 2; $t->a = 1; var_dump($s == $t);
echo "14: "; $u = new stdClass; $u->a = 1; $w = new stdClass; $w->a = 2; var_dump($u < $w, $u <=> $w, $w <=> $u);
echo "15: "; var_dump(new H == true, new H == false);
echo "16: "; var_dump(new H == null, (bool) new H, !new H);
echo "17: "; $x = new H; $y = $x; unset($x); echo $y->v, "\n";
// 18: in obj_handles_later.php
echo "19: "; $list = [new H, new H]; foreach ($list as $item) { $item->v = 8; } echo $list[0]->v, $list[1]->v, "\n";
echo "20: "; $m = new H; $n = [$m, $m]; $n[0]->v = 4; echo $n[1]->v, "\n";
echo "21: "; echo spl_object_id($m) === spl_object_id($n[1]) ? "same" : "diff", "\n";
echo "22: "; $k = new H; $k2 = $k; var_dump(spl_object_hash($k) === spl_object_hash($k2), strlen(spl_object_hash($k)));
echo "23: "; $r1 = new stdClass; $r1->self = $r1; var_dump($r1 == $r1, $r1 === $r1);
echo "24: "; $z1 = new stdClass; $z1->x = [1, 2]; $z2 = new stdClass; $z2->x = [1, 2]; var_dump($z1 == $z2);
echo "25: "; echo in_array(new H, [new H]) ? "y" : "n", in_array(new H, [new H], true) ? "y" : "n", "\n";
echo "26: "; echo array_search($m, [new H, $m], true), "\n";
echo "27: "; $st = new H; $arr2 = [$st]; $arr2[0] = new H; $arr2[0]->v = 6; echo $st->v, "\n";
echo "28: "; $s1 = new stdClass; $s1->a = 1; $s2 = new stdClass; $s2->a = 1; $s2->b = 2; var_dump($s1 == $s2, $s1 < $s2, $s1 <=> $s2, $s2 <=> $s1);
echo "29: "; $t1 = new stdClass; $t1->a = 1; $t2 = new stdClass; $t2->b = 1; var_dump($t1 == $t2, $t1 < $t2, $t1 > $t2, $t1 <=> $t2);
echo "30: "; var_dump(new H <=> new H2, new H < new H2, new H > new H2);
// 31: in obj_handles_later.php
echo "32: "; var_dump(new H == "str", new H == []);
// 33: in obj_handles_later.php
// 34: in obj_handles_later.php
echo "35: "; class H3 { public $v = 0; private $p = 1; function setp($v) { $this->p = $v; } } $h3a = new H3; $h3b = new H3; $h3b->setp(2); var_dump($h3a == $h3b);
echo "36: "; $sw = new H; $sw2 = $sw; $sw = new H; $sw->v = 3; echo $sw2->v, "\n";
