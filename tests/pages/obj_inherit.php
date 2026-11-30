<?php
class A1 { public $p = "A"; function who() { return "A1"; } function call() { return $this->who(); } static function sw() { return "A1"; } static function lsb() { return static::sw(); } static function slf() { return self::sw(); } static function create() { return new static; } static function cself() { return new self; } }
class B1 extends A1 { public $p = "B"; function who() { return "B1"; } function par() { return parent::who(); } static function sw() { return "B1"; } }
echo "1: "; echo (new B1)->call(), "\n";
echo "2: "; echo (new B1)->par(), "\n";
echo "3: "; echo B1::lsb(), B1::slf(), A1::lsb(), "\n";
echo "4: "; echo get_class(B1::create()), get_class(B1::cself()), "\n";
echo "5: "; echo (new B1)->p, "\n";
echo "6: "; echo get_parent_class(new B1), "|", var_export(get_parent_class(new A1), true), "\n";
echo "7: "; echo (new B1) instanceof A1 ? "y" : "n", is_subclass_of(new B1, 'A1') ? "y" : "n", is_subclass_of(new A1, 'A1') ? "y" : "n", is_a(new B1, 'A1') ? "y" : "n", "\n";
echo "8: "; class C1 { function __construct() { echo "C1 "; } } class D1 extends C1 {} new D1; echo "\n";
echo "9: "; class D2 extends C1 { function __construct() { echo "D2 "; } } new D2; echo "\n";
echo "10: "; class D3 extends C1 { function __construct() { parent::__construct(); echo "D3 "; } } new D3; echo "\n";
echo "11: "; class E1 { private $x = "E1"; function get() { return $this->x; } } class F1 extends E1 { public $x = "F1"; } $f = new F1; echo $f->get(), $f->x, "\n";
echo "12: "; var_dump(new F1);
echo "13: "; class G1 { protected function pr() { return "pr"; } } class G2 extends G1 { function pub() { return $this->pr(); } } echo (new G2)->pub(), "\n";
echo "14: "; class H1a { public static $c = 0; static function inc() { static::$c++; return static::$c; } } class H1b extends H1a {} H1b::inc(); echo H1a::$c, H1b::$c, "\n";
echo "15: "; class I1 { public static $c = 0; } class I2 extends I1 { public static $c = 10; } I2::$c++; echo I1::$c, I2::$c, "\n";
echo "16: "; class J1 { function f() { return static::class . "|" . self::class . "|" . get_class($this) . "|" . get_called_class(); } } class J2 extends J1 {} echo (new J2)->f(), "\n";
echo "17: "; class K1 { static function make() { return static::class; } } class K2 extends K1 { static function make2() { return parent::make(); } } echo K2::make2(), "\n";
echo "18: "; class L1 { static function n() { return static::class; } } class L2 extends L1 { static function m() { return L1::n(); } } echo L2::m(), "\n";
// 19: in obj_inherit_later.php
// 20: in obj_inherit_later.php
echo "21: "; class R1 { function __construct(public $a = 1) {} } class R2 extends R1 { function __construct(public $b = 2) { parent::__construct(5); } } $r = new R2; echo $r->a, $r->b, "\n";
echo "22: "; echo implode(",", class_parents(new R2)), "\n";
echo "23: "; class S1 { const X = 'S1'; function f() { return static::X . self::X; } } class S2 extends S1 { const X = 'S2'; } echo (new S2)->f(), "\n";
echo "24: "; var_dump(new B1 == new B1, new B1 == new A1);
echo "25: "; class T1 { private function p() { return "T1p"; } function callp() { return $this->p(); } } class T2 extends T1 { function p() { return "T2p"; } } echo (new T2)->callp(), "\n";
// 26: in obj_inherit_later.php
echo "27: "; class V1 { function f() { return "V1"; } } class V2 extends V1 { function f() { return "V2>" . parent::f(); } } class V3 extends V2 { function f() { return "V3>" . parent::f(); } } echo (new V3)->f(), "\n";
echo "28: "; class W1 { public $list = [1]; } class W2 extends W1 { public $list = [2, 3]; } echo count((new W2)->list), "\n";
echo "29: "; class X1 { static function inst() { return new static(); } } class X2 extends X1 {} echo get_class(X2::inst()), get_class(X1::inst()), "\n";
echo "30: "; class Y1 { public function __construct() { $this->init(); } protected function init() { echo "Y1init "; } } class Y2 extends Y1 { protected function init() { echo "Y2init "; } } new Y2; echo "\n";
echo "32: "; class ZA { function who() { return __CLASS__ . "/" . static::class; } } class ZB extends ZA {} echo (new ZB)->who(), "\n";
echo "33: "; class ZC { public $p = 1; } class ZD extends ZC { public $q = 2; } echo json_encode(get_object_vars(new ZD)), "\n";
