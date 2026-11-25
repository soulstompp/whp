<?php
class P1 { public $a; public $b = 2; public $c = [1, 2]; public ?int $d = null; public int $e; public $f = self::K; const K = 'k'; public $g = 1 + 2; }
echo "1: "; $p = new P1; var_dump($p->a);
echo "2: "; echo $p->b, count($p->c), $p->f, $p->g, "\n";
echo "3: "; var_dump($p->d);
echo "4: "; var_dump(isset($p->e));
// 5: at 5b2
echo "6: "; $p->e = 5; echo $p->e, "\n";
echo "7: "; $p->e = "7"; var_dump($p->e);
// 8: at 5b2
echo "9: "; $p->e = 7.0; var_dump($p->e);
// 10: at 5b2
echo "11: "; var_dump(property_exists($p, 'zz'), property_exists($p, 'e'), property_exists('P1', 'b'));
echo "12: "; unset($p->b); var_dump(isset($p->b), property_exists($p, 'b'));
echo "13: "; echo $p->b ?? "gone", "\n";
// 14: at 5b2
echo "15: "; $p->b = 9; echo $p->b, "\n";
// 16: in obj_props_later.php
echo "17: "; class P3 { public float $f = 1; } var_dump((new P3)->f);
echo "18: "; class P4 { public ?P1 $o = null; } $r = new P4; $r->o = new P1; echo get_class($r->o), "\n";
echo "19: "; var_dump(get_object_vars(new P1));
echo "20: "; class P5 { public $x = 1; protected $y = 2; private $z = 3; function v() { return get_object_vars($this); } } echo implode(",", array_keys(get_object_vars(new P5))), "|", implode(",", array_keys((new P5)->v())), "\n";
echo "21: "; $s = new P5; foreach ($s as $k => $v) echo "$k=$v "; echo "\n";
echo "22: "; var_dump((array) new P5);
echo "23: "; echo json_encode(array_keys((array) new P5)), "\n";
echo "24: "; class P6 { public bool $b = false; } $t = new P6; $t->b = 1; var_dump($t->b); $t->b = "0"; var_dump($t->b);
// 25: at 5b2
echo "26: "; class P8 { public $a = 1, $b = 2; var $c = 3; } $o = new P8; echo $o->a, $o->b, $o->c, "\n";
echo "27: "; $o->{'a'} = 5; $n = 'b'; echo $o->{'a'}, $o->$n, "\n";
echo "28: "; class P9 { public $arr = ['k' => ['n' => 1]]; } echo (new P9)->arr['k']['n'], "\n";
echo "29: "; class PA { public string $s = "x"; } $w = new PA; $w->s = 5; var_dump($w->s); $w->s = 1.5; var_dump($w->s); $w->s = true; var_dump($w->s);
// 30: at 5b2
// 31: at 5b2
// 32: in obj_props_later.php
echo "33: "; #[AllowDynamicProperties] class PD {} $pd = new PD; $pd->dyn = 1; var_dump($pd);
echo "34: "; $st = new stdClass; $st->dyn = 1; echo $st->dyn, "\n";
echo "35: "; class PE { function __set($n, $v) { echo "set $n "; } } $pe = new PE; $pe->dyn = 1; echo "\n";
echo "36: "; class PF { public int $i; } $pf = new PF; var_dump($pf); print_r($pf); echo "\n"; var_export($pf); echo "\n";
echo "37: "; class PG { public $x = PHP_INT_MAX; public $y = PG::class; public $z = [self::class => 1]; } $pg = new PG; echo $pg->x, $pg->y, key($pg->z), "\n";
// 38: at 5b2
// 39: at 5b2
// 40: at 5b2
