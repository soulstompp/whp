<?php
class M1 { public $x = 1; function get() { return $this->x; } function set($v) { $this->x = $v; return $this; } static function s() { return "s"; } }
echo "1: "; $m = new M1; echo $m->set(5)->get(), "\n";
echo "2: "; echo (new M1)->get(), "\n";
echo "3: "; echo new M1 instanceof M1 ? "y" : "n", "\n";
echo "4: "; echo M1::s(), $m::s(), $m->s(), "\n";
echo "5: "; $f = 'get'; echo $m->$f(), $m->{'g' . 'et'}(), "\n";
// 6: in obj_methods_later.php
// 7: in obj_methods_later.php
// 8: in obj_methods_later.php
// 9: in obj_methods_later.php
echo "10: "; class M2 { function __construct(public int $a, protected $b = 2, private readonly string $c = "c") {} function all() { return $this->a . $this->b . $this->c; } } echo (new M2(1))->all(), "\n";
echo "11: "; var_dump(new M2(3, 4, "z"));
echo "12: "; class M3 { public $log = ""; function __construct($v) { $this->log = "c$v"; } } echo (new M3(7))->log, "\n";
echo "13: "; class M4 { function M4() { return "plain"; } } $o = new M4; echo $o->M4(), "\n";
echo "14: "; echo (new M1())->x, "\n";
echo "15: "; echo new M1()->x, new M1()->get(), "\n";
echo "16: "; $cls = 'M1'; echo (new $cls)->x, "\n";
echo "17: "; $cls = ['k' => 'M1']; echo (new $cls['k'])->x, "\n";
echo "18: "; class M5 { public $p = 'M1'; } $h = new M5; echo get_class(new $h->p), "\n";
echo "19: "; echo get_class(new (trim(' M1 '))), "\n";
echo "20: "; class M6 { function __construct(public $v = new M1) {} } echo get_class((new M6)->v), "\n";
// 21: in obj_methods_later.php
// 22: in obj_methods_later.php
echo "23: "; class M8 { function m() { return __METHOD__ . "|" . __FUNCTION__ . "|" . __CLASS__ . "|" . static::class; } } echo (new M8)->m(), "\n";
echo "24: "; echo method_exists('M1', 'GET') ? "y" : "n", "\n";
echo "25: "; echo $m->GET(), M1::S(), "\n";
// 26: in obj_methods_later.php
echo "27: "; class MA { function __construct() { echo "ctor "; } } $x = new MA; echo "\n";
echo "28: "; class MB { public function __construct(public array $list = []) {} } echo count((new MB([1, 2]))->list), "\n";
echo "29: "; echo (new M1)->set(3)?->get(), "\n";
echo "30: "; $n = null; var_dump($n?->get());
echo "31: "; var_dump($n?->a->b);
// 32: in obj_methods_later.php
// 33: in obj_methods_later.php
echo "34: "; class ME { function f(&$r) { $r++; } } $v = 1; (new ME)->f($v); echo $v, "\n";
// 35: in obj_methods_later.php
echo "36: "; echo implode(",", get_class_methods('M1')), "\n";
echo "37: "; class MG { private function priv() {} protected function prot() {} public function pub() {} function all() { return get_class_methods($this); } } echo implode(",", get_class_methods('MG')), "|", implode(",", (new MG)->all()), "\n";
// 38: in obj_methods_later.php
echo "39: "; class MI { function __construct() { return "ignored"; } } var_dump(get_class(new MI));
echo "40: "; $o = new M1; $o2 = $o->set(8); var_dump($o === $o2);
echo "41: "; class MJ { function f() { return $this; } } echo get_class((new MJ)->f()->f()->f()), "\n";
// 42: in obj_methods_later.php
// 43: in obj_methods_later.php
// 44: in obj_methods_later.php
