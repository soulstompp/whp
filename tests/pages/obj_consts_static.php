<?php
class K { const A = 1; const B = self::A + 1; public const C = "c"; protected const D = 'd'; private const E = 'e'; const ARR = [1, 2]; static function d() { return self::D . static::E; } }
echo "1: "; echo K::A, K::B, K::C, K::ARR[1], "\n";
echo "2: "; echo K::d(), "\n";
echo "3: "; $k = new K; echo $k::A, "\n";
echo "4: "; $n = 'K'; echo $n::A, constant('K::B'), constant("$n::C"), "\n";
echo "5: "; $c = 'A'; echo K::{$c}, "\n";
echo "6: "; class K2 extends K { const A = 10; } echo K2::A, K2::B, "\n";
echo "7: "; class K3 { const X = 'x'; function f() { return static::X; } } class K4 extends K3 { const X = 'y'; } echo (new K4)->f(), "\n";
echo "8: "; class K5 { final const F = 1; } echo K5::F, "\n";
// 9: in obj_consts_static_later.php
class S { public static $n = 1; public static $arr = []; static function add($v) { static::$arr[] = $v; return count(self::$arr); } }
echo "10: "; S::$n++; S::$n += 5; echo S::$n, "\n";
echo "11: "; S::add(1); echo S::add(2), "\n";
echo "12: "; $r = &S::$n; $r = 100; echo S::$n, "\n";
echo "13: "; $name = 'n'; echo S::$$name, S::${'n'}, "\n";
echo "14: "; $cls = 'S'; echo $cls::$n, "\n";
echo "15: "; class S2 { static function f() { return isset($this) ? "this" : "nothis"; } } echo S2::f(), "\n";
echo "16: "; class S3 { public static $o; } S3::$o = new stdClass; S3::$o->x = 1; echo S3::$o->x, "\n";
echo "17: "; S::$arr['k'] = 'v'; echo S::$arr['k'], "\n";
echo "18: "; echo isset(S::$n) ? "y" : "n", isset(S::$nope) ? "y" : "n", "\n";
echo "19: "; class K7 { const A = K8::B . "!"; } class K8 { const B = "b"; } echo K7::A, "\n";
echo "20: "; echo defined('K::A') ? "y" : "n", defined('K::Z') ? "y" : "n", defined('K::D') ? "y" : "n", "\n";
echo "21: "; enum KE: int { case One = 1; const ALIAS = self::One; } echo KE::ALIAS->value, "\n";
echo "22: "; class K9 { const C = 'k9'; } $o = new K9; echo $o::C, "\n";
echo "23: "; echo K::class, "\n";
echo "24: "; class SS { static $x = 'a'; } class ST extends SS { } ST::$x = 'b'; echo SS::$x, "\n";
echo "25: "; class SU { static $x = 'a'; } class SV extends SU { static $x = 'v'; } SV::$x = 'w'; echo SU::$x, SV::$x, "\n";
echo "26: "; class SW { public static $count = 0; function __construct() { self::$count++; } } new SW; new SW; echo SW::$count, "\n";
echo "27: "; class SX { static function f() { static $calls = 0; return ++$calls; } } class SY extends SX {} SX::f(); SX::f(); echo SY::f(), SX::f(), "\n";
echo "28: "; class SZ { function f() { static $n = 0; return ++$n; } } $a = new SZ; $b = new SZ; $a->f(); echo $b->f(), "\n";
echo "29: "; class KA { const LIST = ['a' => [1, 2]]; } echo KA::LIST['a'][1], count(KA::LIST), "\n";
echo "30: "; class KB { const X = 2 ** 3 . "x"; const Y = PHP_EOL === "\n" ? "nl" : "other"; const Z = KB::X . KB::Y; } echo KB::Z, "\n";
echo "31: "; var_dump(S::$arr);
echo "32: "; class KC { public static ?KC $inst = null; static function get() { return self::$inst ??= new self; } } var_dump(KC::get() === KC::get());
