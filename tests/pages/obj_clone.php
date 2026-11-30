<?php
class Cl { public $a = 1; public $arr = [1]; public $o; function __construct() { $this->o = new stdClass; $this->o->v = 1; } }
echo "1: "; $x = new Cl; $y = clone $x; $y->a = 2; echo $x->a, $y->a, "\n";
echo "2: "; $y->arr[] = 2; echo count($x->arr), count($y->arr), "\n";
echo "3: "; $y->o->v = 9; echo $x->o->v, "\n";
echo "4: "; class Deep { public $o; function __construct() { $this->o = new stdClass; } function __clone() { $this->o = clone $this->o; echo "cl "; } } $d = new Deep; $e = clone $d; $e->o->k = 1; var_dump(isset($d->o->k));
echo "5: "; var_dump($x == $y, $x === $y, $y === $y);
echo "6: "; class C2 { public $n = 0; function __clone() { $this->n++; } } $c = new C2; $c2 = clone $c; $c3 = clone $c2; echo $c->n, $c2->n, $c3->n, "\n";
echo "7: "; class C3 { private function __clone() {} static function dup($o) { return clone $o; } } $p = new C3; echo get_class(C3::dup($p)), "\n";
echo "8: "; try { clone new C3; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "9: "; try { $z = 5; clone $z; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; $r = 1; $h = new stdClass; $h->r = &$r; $k = clone $h; $k->r = 2; echo $r, "\n";
echo "11: "; $s = new stdClass; $s->a = 1; $t = clone $s; $t->b = 2; var_dump(isset($s->b));
echo "12: "; $u = clone(new Cl); echo $u->a, "\n";
echo "13: "; $v = clone($x, ['a' => 42]); echo $v->a, $x->a, "\n";
echo "14: "; var_dump(clone (object) ['a' => 1]);
echo "15: "; class C5 { public $list = []; } $l = new C5; $l->list[] = new stdClass; $m = clone $l; $m->list[0]->q = 1; var_dump(isset($l->list[0]->q));
echo "16: "; class C6 { public $id; function __clone() { echo "in-clone a=", $this->id, " "; $this->id = "copy"; } } $o6 = new C6; $o6->id = "orig"; $o7 = clone $o6; echo $o6->id, $o7->id, "\n";
echo "17: "; $v2 = clone((object) ["a" => 1], ["nope" => 1]); var_dump(isset($v2->nope));
echo "18: "; class C7 { public $n = 0; function __clone() { echo "hook "; } } $w = clone(new C7, ['n' => 5]); echo $w->n, "\n";
echo "19: "; $arr = [new stdClass]; $arr2 = $arr; $arr2[0]->z = 1; var_dump(isset($arr[0]->z));
// 20: in obj_clone_later.php
// 21: in obj_clone_later.php
