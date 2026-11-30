<?php
// PHP marks a parameter whose default is null nullable, and takes an optional parameter before
// the last required one as required, deprecating each as it compiles the function, the method
// or the trait that declares it, named as PHP names it.
namespace N;
class C { function m($a = 1, $b) { return "$a$b"; } static function s(int $x = null) { var_dump($x); } }
function f($a = 1, $b) {}
interface I { function i($a = 1, $b); }
abstract class A { abstract function ab(int $q = null); }
trait T { function t($a = 1, $b) { return "t$a$b"; } }
trait Unused { function u(int $u = null) {} }
class U { use T; }
class V { use T; }
enum E { case X; function e(int $w = null) { return $w; } }
echo (new C)->m(1, 2), "\n";
C::s();
echo (new U)->t(3, 4), (new V)->t(5, 6), "\n";
var_dump(E::X->e());
try { (new C)->m(b: 2); } catch (\ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { (new C)->m(); } catch (\ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
function h(int $a = null, $b) { return $a; }
var_dump(h(null, 1));
try { h(b: 1); } catch (\ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { h("x", 1); } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
function k(int|string $a = null) { return $a; }
try { k([]); } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
function g($a = 1, $b = 2, $c, ...$rest) { return func_num_args(); }
var_dump(g(1, 2, 3, 4));
function j(?int $a = null, $b) { return $a; }
function l(mixed $a = null, $b) { return $a; }
function m(int $a = NULL, int $b = \null) { return [$a, $b]; }
var_dump(j(null, 1), l(null, 1), m());
