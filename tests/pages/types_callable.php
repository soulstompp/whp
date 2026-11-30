<?php
class A { static function s() {} function i() {} private function p() {} protected static function ps() {} function __invoke() {}
  function inside() { return [c([$this, 'p']), c(['A', 'ps']), c('A::ps'), c([self::class, 'p'])]; } }
class B extends A { function viaB() { return [c(['A', 'ps']), c('parent::s'), c(['parent', 's']), c('self::i'), c('static::s')]; } }
class M { function __call($n, $a) {} static function __callStatic($n, $a) {} }
class N { function __call($n, $a) {} }
function c(callable $f) { return "ok"; }
function cn(?callable $f) { return "ok"; }
function cr(): callable { return ['A', 'nope']; }
$cases = [
 ['A', 's'], ['a', 'S'], ['A', 'i'], ['A', 'p'], ['A', 'ps'], ['A', 'nope'], ['Nope', 's'], [new A, 'i'], [new A, 's'], [new A, 'p'], [new A, 'nope'],
 'A::s', 'a::S', 'A::i', 'A::p', 'A::nope', '\A::s', 'Nope::s', 'strlen', 'STRLEN', '\strlen', 'nope', ['M', 'anything'], [new M, 'anything'], [new N, 'x'], ['N', 'x'],
 'M::x', 'N::x', [1 => 'A', 0 => 's'], ['A', 's', 3], ['A'], [new A], new A, new B, 'A::__construct', ['A', '__construct'], [new A, '__construct'],
 'parent::s', 'B::parent::s',
 [5, 's'], ['A', 5], ' strlen', 'A ::s', 'A::s ', 'A::',
];
foreach ($cases as $n => $f) { echo $n + 1, ": "; try { var_dump(c($f)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } }


echo "n: "; var_dump(cn(null));
echo "r: "; try { cr(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
