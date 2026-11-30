<?php
// While `clone()` makes a copy, each readonly property may be set once more by `__clone`, and
// once more by the properties `clone()` sets. Given properties, `clone()` is a call: what PHP
// throws setting one is thrown inside it, a trace showing it with its arguments, which it holds
// until the copy is done.
readonly class Clazz {
    public function __construct(public public(set) string $a, public public(set) string $b) {}
    public function __clone() { $this->b = '__clone'; }
}
$c = new Clazz('default', 'default');
var_dump(clone($c, ['a' => "with"]));
var_dump(clone($c, ['b' => "with"]));
var_dump(clone($c, ['a' => "x", 'b' => "y"]));
var_dump(clone $c);
class F { public function __construct(public public(set) readonly string $a) {} public function __clone() { $this->a = 'z'; } }
$x = new stdClass;
var_dump(clone(new F('q'), ['a' => 'w']));
var_dump(clone new F('q'));
class G { public function __construct(public public(set) readonly string $a, public int $n = 0) {} }
var_dump(clone(new G('q'), ['a' => 'w']));
$y = clone(new G('q'), ['a' => 'w', 'n' => 5]);
var_dump($y);
class R { public function __construct(public readonly int $a) {} }
try { clone(new R(1), ['a' => 'x']); } catch (Error $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
function g() { return clone(new R(1), ['a' => []]); }
try { g(); } catch (Error $e) { echo $e->getTraceAsString(), "\n"; var_dump(count($e->getTrace()[0]['args'])); }
class D { public function __construct(public readonly string $a) {} public function __clone() { $this->a = 'z'; } }
$d = new D('q');
try { var_dump(clone($d, ['a' => 'w'])); } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo spl_object_id(new stdClass), "\n";
class E { public function __construct(public readonly string $a) {} }
$e = new E('q');
echo spl_object_id(new stdClass), "\n";
try { var_dump(clone($e, ['a' => 'w'])); } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo spl_object_id(new stdClass), "\n";
unset($e);
echo spl_object_id(new stdClass), "\n";
