<?php
trait T1 { public $tp = "tp"; function hi() { return "T1hi"; } static function st() { return static::class; } function who() { return self::class . "|" . __CLASS__ . "|" . __TRAIT__ . "|" . static::class; } }
trait T2 { function hi() { return "T2hi"; } function bye() { return "T2bye"; } }
class C1 { use T1; }
echo "1: "; echo (new C1)->hi(), (new C1)->tp, "\n";
echo "2: "; echo C1::st(), "\n";
echo "3: "; echo (new C1)->who(), "\n";
class C2 { use T1, T2 { T1::hi insteadof T2; T2::hi as hi2; bye as protected pbye; } function callp() { return $this->pbye(); } }
echo "4: "; $c = new C2; echo $c->hi(), $c->hi2(), $c->bye(), $c->callp(), "\n";
class B { function hi() { return "Bhi"; } }
trait T3 { function hi() { return "T3hi+" . parent::hi(); } }
class C3 extends B { use T3; }
echo "5: "; echo (new C3)->hi(), "\n";
class C4 extends B { use T3; function hi() { return "C4hi"; } }
echo "6: "; echo (new C4)->hi(), "\n";
trait T4 { abstract function need(); function use_() { return $this->need(); } }
class C5 { use T4; function need() { return "need"; } }
echo "7: "; echo (new C5)->use_(), "\n";
trait T5 { static $count = 0; static function inc() { return ++static::$count; } }
class C6 { use T5; } class C7 { use T5; }
echo "8: "; C6::inc(); C6::inc(); echo C6::inc(), C7::inc(), "\n";
trait T6 { use T1; function more() { return "more"; } }
class C8 { use T6; }
echo "9: "; echo (new C8)->hi(), (new C8)->more(), "\n";
echo "10: "; echo implode(",", class_uses(new C2)), "|", implode(",", class_uses(new C8)), "|", implode(",", class_uses(new C3)), "\n";
echo "11: "; var_dump((new C1) instanceof T1);
trait T7 { function f() { static $n = 0; return ++$n; } }
class C9 { use T7; } class C10 { use T7; }
echo "12: "; (new C9)->f(); echo (new C9)->f(), (new C10)->f(), "\n";
trait T8 { public const TC = 'tc'; } class C11 { use T8; }
echo "13: "; echo C11::TC, "\n";
trait T9 { private $secret = "s"; function sec() { return $this->secret; } } class C12 { use T9; }
echo "14: "; echo (new C12)->sec(), "\n";
echo "15: "; var_dump(new C2);
echo "16: "; class C13 { use T2 { bye as farewell; } } $o = new C13; echo $o->bye(), $o->farewell(), "\n";
echo "17: "; echo implode(",", get_class_methods('C13')), "\n";
echo "18: "; trait T10 { function m() { return __FUNCTION__ . "|" . __METHOD__; } } class C14 { use T10 { m as n; } } echo (new C14)->n(), (new C14)->m(), "\n";
echo "19: "; trait T11 { function v() { return $this->val; } } class C15 { use T11; private $val = "private-from-trait"; } echo (new C15)->v(), "\n";
echo "20: "; trait T12 { public function __construct(public $x = "tx") {} } class C16 { use T12; } echo (new C16)->x, "\n";
echo "21: "; class C17 extends C1 {} echo (new C17)->hi(), implode(",", class_uses('C17')), "|", "\n";
echo "22: "; trait T13 { function m() { return "T13"; } } class P18 { function m() { return "P18"; } } class C18 extends P18 { use T13; } echo (new C18)->m(), "\n";
echo "23: "; trait T14 { public static function create() { return new static; } } class C19 { use T14; } class C20 extends C19 {} echo get_class(C20::create()), "\n";
echo "24: "; trait T15 { public $p = 1; } class C21 { use T15; public $p = 1; } echo (new C21)->p, "\n";
// 25: in obj_traits_later.php
