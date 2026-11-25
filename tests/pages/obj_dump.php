<?php
class D { public $a = 1; protected $b = 2; private $c = 3; public ?D $n = null; public int $u; public $arr = [1, 'k' => 'v']; public float $f = 1.0; }
echo "1:\n"; var_dump(new D);
echo "2:\n"; print_r(new D); echo "\n";
echo "3:\n"; var_export(new D); echo "\n";
echo "4:\n"; $o = new stdClass; $o->self = $o; var_dump($o);
echo "5:\n"; print_r($o); echo "\n";
echo "6:\n"; $p = new stdClass; $p->a = new stdClass; $p->b = $p->a; var_dump($p); print_r($p); echo "\n";
echo "7:\n"; class Dbg { private $s = 1; function __debugInfo() { return ['shown' => 2]; } } var_dump(new Dbg); print_r(new Dbg); echo "\n"; var_export(new Dbg); echo "\n";
echo "8:\n"; var_dump([new stdClass, 'k' => (object) ['x' => [1]]]);
echo "9:\n"; var_export((object) ['a' => 1, 'b' => [1]]); echo "\n";
echo "10:\n"; var_export([(object) [], 'k' => (object) ['z' => null]]); echo "\n";
echo "11:\n"; print_r((object) []); echo "|"; print_r([]); echo "|\n";
echo "12:\n"; echo print_r(new stdClass, true), "|\n";
echo "13:\n"; $d = new D; $d->n = $d; print_r($d); echo "\n";
echo "14:\n"; var_dump((object) ['x' => 1.0, 'y' => null, 'z' => false, 'w' => -0.0, 'v' => 1e100]);
echo "15:\n"; $q = new stdClass; $q->{'0'} = 'a'; $q->{'1x'} = 'b'; $q->{"quo'te"} = 'c'; var_dump($q); var_export($q); echo "\n";
echo "16:\n"; $r = 5; $s = new stdClass; $s->r = &$r; var_dump($s); print_r($s); echo "\n"; var_export($s); echo "\n";
echo "17:\n"; class E { public $a = 1; private $p = 'E'; } class F extends E { public $b = 2; private $p = 'F'; protected $q = 3; } var_dump(new F); print_r(new F); echo "\n"; var_export(new F); echo "\n";
echo "18:\n"; #[AllowDynamicProperties] class G { public $z = 1; public $a = 2; } $g = new G; $g->dyn = 3; unset($g->z); $g->z = 4; var_dump($g);
echo "19:\n"; enum En: string { case A = 'a'; } var_dump([En::A]); print_r([En::A]); echo "\n"; var_export([En::A]); echo "\n";
// 20: in obj_dump_later.php
// 21: in obj_dump_later.php
// 22: in obj_dump_later.php
// 23: in obj_dump_later.php
echo "24:\n"; print_r((object) ['a' => (object) ['b' => [1, (object) []]]]); echo "\n";
// 25: in obj_dump_later.php
echo "26:\n"; $x = new stdClass; $arr = [$x, $x]; var_dump($arr);
echo "27:\n"; $n1 = new stdClass; $n2 = new stdClass; $n1->o = $n2; $n2->o = $n1; var_dump($n1); print_r($n1); echo "\n";
echo "28:\n"; class Pr { private ?Pr $child = null; protected array $list = []; } var_export(new Pr); echo "\n";
echo "29:\n"; $e = new Exception("m", 3); print_r(array_keys((array) $e)); echo "\n";
// 30: in obj_dump_later.php
